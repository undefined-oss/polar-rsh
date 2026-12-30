//! The JSON shapes Outpost exchanges with Polar: the configuration, the
//! snapshots and grants it pulls, and the reads it answers.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as JsonValue};

use super::reducer::Reducer;

/// Polar's configuration of an organization's reducers, as the
/// `/v1/outpost/configuration` route answers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Configuration {
    pub organization_id: String,
    #[serde(default)]
    pub reducers: Vec<Reducer>,
    /// Every version of the organization's benefits.
    #[serde(default)]
    pub benefits: Vec<ConfigurationBenefit>,
}

/// A benefit as the configuration carries it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConfigurationBenefit {
    pub id: String,
    pub external_id: Option<String>,
    #[serde(default)]
    pub metadata: Map<String, JsonValue>,
}

/// Polar's totals of a customer's usage before a cutoff.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub reducer_id: String,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub customer_exists: bool,
    /// Whether the customer is billed on the reducer's meter version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_billed: Option<bool>,
    pub version: i64,
    /// The last instant Polar's totals cover; bucket starts are
    /// microseconds.
    pub cold_until: i64,
    pub count: i64,
    pub sum: JsonNumber,
    pub min: Option<JsonNumber>,
    pub max: Option<JsonNumber>,
    /// A unique reducer's values: their 16-byte hashes in base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_hashes: Option<String>,
    /// A last reducer's latest value, and its event's timestamp in
    /// microseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<JsonNumber>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_at: Option<i64>,
}

/// A JSON number, keeping its integer-ness.
pub type JsonNumber = serde_json::Number;

pub(super) fn number_value(number: &JsonNumber) -> f64 {
    number.as_f64().unwrap_or_default()
}

/// Polar's answer about the pending events a snapshot counts.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Confirmed {
    pub ids: Vec<String>,
    /// Read with the ids: it counts exactly those.
    pub snapshot: Snapshot,
}

/// A benefit a customer holds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SnapshotBenefit {
    pub id: String,
    pub external_id: Option<String>,
    /// Both `None` for a grant to the customer, which counts for each of
    /// its members.
    pub member_id: Option<String>,
    pub external_member_id: Option<String>,
}

/// Polar's snapshot of a customer's granted benefits.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrantsSnapshot {
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub customer_exists: bool,
    pub version: i64,
    pub benefits: Vec<SnapshotBenefit>,
}

/// One page of Polar's changes: snapshots and grants past a cursor.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Changes {
    pub changes: Vec<Snapshot>,
    #[serde(default)]
    pub grants: Vec<GrantsSnapshot>,
    pub cursor: String,
    pub has_more: bool,
    /// Changes were missed: every snapshot may be stale.
    pub reset: bool,
    pub configuration_changed: bool,
    /// Seconds.
    pub next_poll_in: f64,
}

/// A customer's metered balance, as Outpost reads it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomerMeter {
    pub meter_id: String,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub consumed_units: JsonNumber,
    pub credited_units: JsonNumber,
    pub balance: JsonNumber,
}

/// The benefit the customer holds, with its metadata.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct GrantedBenefit {
    pub id: String,
    pub external_id: Option<String>,
    pub metadata: Map<String, JsonValue>,
}

/// Which meter a read balances: exactly one of the meter identifiers.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MeterQuery {
    pub meter_id: Option<String>,
    pub external_meter_id: Option<String>,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
}

/// Which grant a benefit check looks for: exactly one of the benefit
/// identifiers, at most one of the member identifiers.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct BenefitQuery {
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub member_id: Option<String>,
    pub external_member_id: Option<String>,
    pub benefit_id: Option<String>,
    pub external_benefit_id: Option<String>,
}
