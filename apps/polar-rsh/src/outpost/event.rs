//! Parsed metering events and the properties reducers filter and aggregate
//! on.

use jiff::Timestamp;
use serde_json::{Map, Value};

use super::errors::OutpostError;

/// An event as a merchant tracks it: the shape of Polar's ingestion API,
/// before validation.
#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
pub struct EventInput {
    /// The event's name.
    pub name: String,
    /// The caller's own identifier for the event: Outpost reconciles local
    /// tracking with Polar's snapshots through it.
    #[serde(default)]
    pub external_id: Option<String>,
    #[serde(default)]
    pub customer_id: Option<String>,
    #[serde(default)]
    pub external_customer_id: Option<String>,
    /// RFC 3339 timestamp; Outpost records the current time when absent.
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub metadata: Map<String, Value>,
}

/// The event key of a customer: `customer:` or `external:` prefixed. Exactly
/// one identifier, as upstream validates.
pub(crate) fn customer_key(
    customer_id: Option<&str>,
    external_customer_id: Option<&str>,
) -> Result<String, OutpostError> {
    if customer_id.is_none() == external_customer_id.is_none() {
        return Err(OutpostError::AmbiguousCustomer);
    }
    Ok(match customer_id {
        Some(customer_id) => format!("customer:{customer_id}"),
        None => format!("external:{}", external_customer_id.expect("exactly one identifier")),
    })
}

impl EventInput {
    /// Parses the event a reducer matches against. The current time stands
    /// in when the caller sent none.
    pub(crate) fn parse(&self) -> Result<Event, OutpostError> {
        let external_customer_id =
            customer_key(self.customer_id.as_deref(), self.external_customer_id.as_deref())?;
        let timestamp = match &self.timestamp {
            Some(raw) => raw.parse::<Timestamp>().map_err(|_| OutpostError::MissingTimezone)?,
            None => Timestamp::now(),
        };
        Ok(Event {
            name: self.name.clone(),
            external_customer_id,
            timestamp,
            metadata: self.metadata.clone(),
        })
    }
}

/// An event as a reducer sees it.
#[derive(Clone, Debug)]
pub(crate) struct Event {
    pub(crate) name: String,
    /// The customer key, `customer:` or `external:` prefixed.
    pub(crate) external_customer_id: String,
    pub(crate) timestamp: Timestamp,
    pub(crate) metadata: Map<String, Value>,
}

/// A meter the webhook's customer state carries, with its credited units.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct WebhookMeter {
    pub meter_id: String,
    pub credited_units: crate::outpost::wire::JsonNumber,
}

/// The `customer.state_changed` webhook payload, as the caller constructs
/// it from whichever API version's webhook layer verified the signature.
/// The handler reads the granted benefits, the customer's identities,
/// existence, timestamp, and active meters.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct CustomerStateChanged {
    /// The benefits the customer holds, each with its member.
    #[serde(default)]
    pub granted_benefits: Vec<WebhookBenefit>,
    /// The customer's Polar ID, when the webhook carries one.
    #[serde(default)]
    pub id: Option<String>,
    /// The customer's ID in the caller's own system, when the webhook
    /// carries one.
    #[serde(default)]
    pub external_id: Option<String>,
    /// Whether the customer exists: `None` when it does.
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// The webhook's timestamp, RFC 3339, on Polar's database clock.
    pub timestamp: String,
    /// The meters the customer's state carries, each with its credited
    /// units.
    #[serde(default)]
    pub active_meters: Vec<WebhookMeter>,
}

/// One benefit the webhook's customer state grants, with its member.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct WebhookBenefit {
    #[serde(default)]
    pub benefit_id: Option<String>,
    #[serde(default)]
    pub external_benefit_id: Option<String>,
    #[serde(default)]
    pub member_id: Option<String>,
    #[serde(default)]
    pub external_member_id: Option<String>,
}

impl CustomerStateChanged {
    /// The grants snapshots of a customer's state webhook: one for each of
    /// its IDs, carrying the benefits the customer holds and the webhook's
    /// timestamp as the version, on Polar's database clock like a pulled
    /// snapshot's.
    pub(crate) fn grants_snapshots(&self) -> Vec<crate::outpost::wire::GrantsSnapshot> {
        use crate::outpost::wire::{GrantsSnapshot, SnapshotBenefit};
        let benefits: Vec<SnapshotBenefit> = self
            .granted_benefits
            .iter()
            .map(|benefit| SnapshotBenefit {
                id: benefit.benefit_id.clone().unwrap_or_default(),
                external_id: benefit.external_benefit_id.clone(),
                member_id: benefit.member_id.clone(),
                external_member_id: benefit.external_member_id.clone(),
            })
            .collect();
        // The webhook's timestamp on Polar's database clock, in
        // microseconds — the same clock a pulled snapshot's version rides.
        let version = self.timestamp_micros();
        let customer_exists = self.deleted_at.is_none();
        // One snapshot per identity: the customer's Polar ID and its
        // external one, when both are present.
        let mut identities: Vec<(Option<String>, Option<String>)> = vec![(self.id.clone(), None)];
        if let Some(external_id) = &self.external_id {
            identities.push((None, Some(external_id.clone())));
        }
        identities
            .into_iter()
            .map(|(customer_id, external_customer_id)| GrantsSnapshot {
                customer_id,
                external_customer_id,
                customer_exists,
                version,
                benefits: benefits.clone(),
            })
            .collect()
    }

    /// The webhook's timestamp, in microseconds since the epoch.
    fn timestamp_micros(&self) -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        match self.timestamp.parse::<jiff::Timestamp>() {
            Ok(timestamp) => timestamp.as_microsecond(),
            // An unparseable timestamp still applies the grants; the
            // version is the clock when the webhook arrived.
            Err(_) => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("the clock is past the epoch")
                .as_micros() as i64,
        }
    }
}

/// How a filter clause or an aggregation reads a property off an event.
#[derive(Clone, Debug)]
pub(crate) enum PropertyReader {
    Name,
    Source,
    Timestamp,
    Metadata(Vec<String>),
}

impl PropertyReader {
    pub(crate) fn new(property: &str) -> Self {
        match property {
            "name" => Self::Name,
            "source" => Self::Source,
            "timestamp" => Self::Timestamp,
            other => Self::Metadata(
                other
                    .strip_prefix("metadata.")
                    .unwrap_or(other)
                    .split('.')
                    .map(str::to_owned)
                    .collect(),
            ),
        }
    }

    pub(crate) fn read(&self, event: &Event) -> Value {
        match self {
            Self::Name => Value::String(event.name.clone()),
            // A merchant's events always come from their users: Polar's
            // system events, the credited ones, never reach Outpost.
            Self::Source => Value::String("user".to_owned()),
            Self::Timestamp => Value::from(event.timestamp.as_second()),
            Self::Metadata(path) => {
                let mut value = Value::Object(event.metadata.clone());
                for part in path {
                    match &value {
                        Value::Object(map) => {
                            let Some(next) = map.get(part) else {
                                return Value::Null;
                            };
                            value = next.clone();
                        }
                        _ => return Value::Null,
                    }
                }
                value
            }
        }
    }
}
