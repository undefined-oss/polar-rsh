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
