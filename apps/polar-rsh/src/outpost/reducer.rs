//! Reducers: Polar's meter aggregation rules, matched against events locally.

use base64::Engine;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::{
    errors::OutpostError,
    event::{Event, PropertyReader},
};

/// A filter clause comparing one property of an event.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilterClause {
    pub property: String,
    pub operator: FilterOperator,
    pub value: Value,
}

/// The comparison a [`FilterClause`] applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterOperator {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "gt")]
    Gt,
    #[serde(rename = "gte")]
    Gte,
    #[serde(rename = "lt")]
    Lt,
    #[serde(rename = "lte")]
    Lte,
    #[serde(rename = "like")]
    Like,
    #[serde(rename = "not_like")]
    NotLike,
}

/// A boolean combination of filter clauses, or of further filters.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Filter {
    pub conjunction: Conjunction,
    #[serde(default)]
    pub clauses: Vec<FilterNode>,
}

/// How the clauses of a [`Filter`] combine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Conjunction {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
}

/// A clause, or a nested filter.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterNode {
    Clause(FilterClause),
    Filter(Filter),
}

/// How a reducer aggregates the events its filter matches.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "func")]
pub enum Aggregation {
    /// The number of matching events.
    #[serde(rename = "count")]
    Count,
    #[serde(rename = "sum")]
    Sum { property: String },
    #[serde(rename = "max")]
    Max { property: String },
    #[serde(rename = "min")]
    Min { property: String },
    /// The sum divided by the count.
    #[serde(rename = "avg")]
    Avg { property: String },
    /// The value of the latest matching event; the greatest on a tie.
    #[serde(rename = "last")]
    Last { property: String },
    /// The number of distinct values of a property.
    #[serde(rename = "unique")]
    Unique { property: String },
}

impl Aggregation {
    pub(crate) fn func(&self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Sum { .. } => "sum",
            Self::Max { .. } => "max",
            Self::Min { .. } => "min",
            Self::Avg { .. } => "avg",
            Self::Last { .. } => "last",
            Self::Unique { .. } => "unique",
        }
    }

    fn property(&self) -> &str {
        match self {
            Self::Count => "",
            Self::Sum { property }
            | Self::Max { property }
            | Self::Min { property }
            | Self::Avg { property }
            | Self::Last { property }
            | Self::Unique { property } => property,
        }
    }
}

/// A meter version a reducer covers: the versions sharing an external ID
/// each have their own reducers, and only one is current.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReducerMeter {
    pub id: String,
    pub external_id: Option<String>,
    pub is_current: bool,
}

/// What a reducer counts: usage the customer consumes, credits Polar grants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReducerKind {
    #[serde(rename = "usage")]
    Usage,
    #[serde(rename = "credit")]
    Credit,
}

/// A meter's aggregation rule as Polar sends it in the configuration.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reducer {
    pub id: String,
    pub kind: ReducerKind,
    #[serde(default)]
    pub filter: Filter,
    pub aggregation: Aggregation,
    #[serde(default)]
    pub meters: Vec<ReducerMeter>,
}

/// An absent filter matches every event.
impl Default for Filter {
    fn default() -> Self {
        Self { conjunction: Conjunction::And, clauses: Vec::new() }
    }
}

const REDUCIBLE: &[&str] = &["count", "sum", "min", "max", "avg", "unique", "last"];

/// Polar aggregates in ways Outpost does not reduce: those meters are
/// unknown to it.
pub(crate) fn is_reducible(reducer: &Reducer) -> bool {
    REDUCIBLE.contains(&reducer.aggregation.func())
}

/// A unique meter's value as Polar hashes it: a type prefix, then SHA-256
/// cut to 16 bytes.
pub fn hash_unique_value(value: &Value) -> Option<[u8; 16]> {
    let canonical = match value {
        Value::Bool(true) => "b:true".to_owned(),
        Value::Bool(false) => "b:false".to_owned(),
        Value::String(text) => format!("s:{text}"),
        Value::Number(number) => {
            let raw = if let Some(int) = number.as_i64() {
                if int == 0 { "0".to_owned() } else { int.to_string() }
            } else if let Some(uint) = number.as_u64() {
                uint.to_string()
            } else {
                let float = number.as_f64()?;
                if !float.is_finite() {
                    return None;
                }
                if float == 0.0 {
                    "0".to_owned()
                } else {
                    let mut raw = format!("{float}");
                    if raw.contains('.') {
                        while raw.ends_with('0') {
                            raw.pop();
                        }
                        if raw.ends_with('.') {
                            raw.pop();
                        }
                    }
                    raw
                }
            };
            format!("n:{raw}")
        }
        _ => return None,
    };
    let digest = Sha256::digest(canonical.as_bytes());
    Some(digest[..16].try_into().expect("SHA-256 yields 16 bytes"))
}

/// The statistics a group of events writes to a bucket.
#[derive(Clone, Debug, Default)]
pub struct BucketStatistics {
    pub count: i64,
    pub sum: f64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// A last reducer's latest event: its timestamp in microseconds, and
    /// its value. The greatest value counts on a tie, as on Polar: no order
    /// of the events decides it.
    pub last: Option<(i64, f64)>,
}

impl BucketStatistics {
    pub(crate) fn quantity(&self, func: &str) -> Result<f64, OutpostError> {
        Ok(match func {
            "count" => self.count as f64,
            "sum" => self.sum,
            "min" => self.min.unwrap_or(0.0),
            "max" => self.max.unwrap_or(0.0),
            "avg" => {
                if self.count != 0 {
                    self.sum / self.count as f64
                } else {
                    0.0
                }
            }
            "last" => self.last.map_or(0.0, |(_, value)| value),
            other => return Err(OutpostError::Redis(format!("Unsupported aggregation: {other}"))),
        })
    }
}

/// A bucket spans 300 seconds; starts are microseconds since the epoch.
pub const BUCKET_SIZE: i64 = 300_000_000;

pub(crate) fn microseconds(timestamp: &Timestamp) -> i64 {
    timestamp.as_microsecond()
}

/// The start of the bucket a timestamp falls in.
pub fn get_bucket_start(timestamp: &Timestamp) -> i64 {
    let epoch = microseconds(timestamp);
    epoch - epoch.rem_euclid(BUCKET_SIZE)
}

/// Polar's snapshot holds a unique reducer's values as their 16-byte hashes,
/// in one base64 string.
pub(crate) fn unique_values(hashes: Option<&str>) -> Vec<String> {
    let raw =
        base64::engine::general_purpose::STANDARD.decode(hashes.unwrap_or("")).unwrap_or_default();
    // Full 16-byte chunks only, as upstream slices them; a trailing partial
    // chunk is malformed input.
    raw.chunks(16)
        .filter(|chunk| chunk.len() == 16)
        .map(|chunk| format!("u:{}", hex(chunk)))
        .collect()
}

/// A last reducer's entry: the event's timestamp and its value.
pub(crate) fn last_entry(at: i64, value: f64) -> String {
    format!("l:{at}:{}", format_num(value))
}

/// Numbers, not strings, cross the wire to Redis: SDKs in other languages
/// may format the same value differently.
pub(crate) fn format_num(value: f64) -> String {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// A compiled filter: what a reducer's filter decides about an event.
#[derive(Clone, Debug)]
pub(crate) enum Matcher {
    Always,
    Never,
    Property { reader: PropertyReader, condition: Condition },
    All(Vec<Matcher>),
    Any(Vec<Matcher>),
}

#[derive(Clone, Debug)]
pub(crate) enum Condition {
    /// A boolean compares by identity: `true` is not 1.
    BoolEq(bool),
    BoolNe(bool),
    Eq(Value),
    Ne(Value),
    Ordering {
        operator: OrderingOperator,
        expected: Value,
        strings: bool,
    },
    Like {
        expected: String,
        contains: bool,
    },
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum OrderingOperator {
    Gt,
    Gte,
    Lt,
    Lte,
}

impl OrderingOperator {
    fn apply_f64(self, actual: f64, expected: f64) -> bool {
        match self {
            Self::Gt => actual > expected,
            Self::Gte => actual >= expected,
            Self::Lt => actual < expected,
            Self::Lte => actual <= expected,
        }
    }

    fn apply_str(self, actual: &str, expected: &str) -> bool {
        match self {
            Self::Gt => actual > expected,
            Self::Gte => actual >= expected,
            Self::Lt => actual < expected,
            Self::Lte => actual <= expected,
        }
    }
}

/// Value equality as Python's `==`: numbers compare across int and float;
/// nothing compares across other types.
fn values_equal(actual: &Value, expected: &Value) -> bool {
    match (actual, expected) {
        (Value::Number(actual), Value::Number(expected)) => actual.as_f64() == expected.as_f64(),
        (Value::String(actual), Value::String(expected)) => actual == expected,
        _ => false,
    }
}

impl Matcher {
    pub(crate) fn matches(&self, event: &Event) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Property { reader, condition } => {
                let actual = reader.read(event);
                match condition {
                    Condition::BoolEq(expected) => actual.as_bool() == Some(*expected),
                    Condition::BoolNe(expected) => {
                        !actual.is_null() && actual.as_bool() != Some(*expected)
                    }
                    Condition::Eq(expected) => {
                        !actual.is_boolean() && values_equal(&actual, expected)
                    }
                    Condition::Ne(expected) => {
                        !actual.is_null()
                            && (actual.is_boolean() || !values_equal(&actual, expected))
                    }
                    Condition::Ordering { operator, expected, strings } => {
                        let ordered = if *strings {
                            match (actual.as_str(), expected.as_str()) {
                                (Some(actual), Some(expected)) => {
                                    Some(operator.apply_str(actual, expected))
                                }
                                _ => None,
                            }
                        } else {
                            match (actual.as_f64(), expected.as_f64()) {
                                (Some(actual), Some(expected)) => {
                                    Some(operator.apply_f64(actual, expected))
                                }
                                _ => None,
                            }
                        };
                        ordered.unwrap_or(false)
                    }
                    Condition::Like { expected, contains } => match actual.as_str() {
                        Some(actual) => actual.contains(expected.as_str()) == *contains,
                        None => false,
                    },
                }
            }
            Self::All(children) => children.iter().all(|child| child.matches(event)),
            Self::Any(children) => children.iter().any(|child| child.matches(event)),
        }
    }
}

pub(crate) fn get_matcher(node: &FilterNode) -> Matcher {
    match node {
        FilterNode::Clause(clause) => {
            let reader = PropertyReader::new(&clause.property);
            let condition = match clause.operator {
                FilterOperator::Eq => {
                    if let Some(expected) = clause.value.as_bool() {
                        Condition::BoolEq(expected)
                    } else {
                        Condition::Eq(clause.value.clone())
                    }
                }
                FilterOperator::Ne => {
                    if let Some(expected) = clause.value.as_bool() {
                        Condition::BoolNe(expected)
                    } else {
                        Condition::Ne(clause.value.clone())
                    }
                }
                FilterOperator::Like | FilterOperator::NotLike => {
                    // Polar compares strings: a number or boolean on either
                    // side matches nothing.
                    let Some(expected) = clause.value.as_str() else {
                        return Matcher::Never;
                    };
                    Condition::Like {
                        expected: expected.to_owned(),
                        contains: clause.operator == FilterOperator::Like,
                    }
                }
                FilterOperator::Gt
                | FilterOperator::Gte
                | FilterOperator::Lt
                | FilterOperator::Lte => {
                    let strings = clause.value.is_string();
                    if !strings && clause.value.as_f64().is_none() {
                        return Matcher::Never;
                    }
                    Condition::Ordering {
                        operator: match clause.operator {
                            FilterOperator::Gt => OrderingOperator::Gt,
                            FilterOperator::Gte => OrderingOperator::Gte,
                            FilterOperator::Lt => OrderingOperator::Lt,
                            _ => OrderingOperator::Lte,
                        },
                        expected: clause.value.clone(),
                        strings,
                    }
                }
            };
            Matcher::Property { reader, condition }
        }
        FilterNode::Filter(filter) => {
            let children: Vec<Matcher> = filter.clauses.iter().map(get_matcher).collect();
            if children.is_empty() {
                return Matcher::Always;
            }
            match filter.conjunction {
                Conjunction::And => Matcher::All(children),
                Conjunction::Or => Matcher::Any(children),
            }
        }
    }
}

/// A reducer compiled for matching: its rule, its filter, and the property
/// its aggregation reads.
#[derive(Clone, Debug)]
pub(crate) struct ReducerMatcher {
    pub(crate) reducer: Reducer,
    matcher: Matcher,
    reader: Option<PropertyReader>,
}

/// Credit reducers count Polar's system events: no local event matches them.
pub(crate) fn with_matchers(reducers: &[Reducer]) -> Vec<ReducerMatcher> {
    reducers
        .iter()
        .filter(|reducer| reducer.kind == ReducerKind::Usage)
        .map(|reducer| ReducerMatcher {
            reducer: reducer.clone(),
            matcher: get_matcher(&FilterNode::Filter(reducer.filter.clone())),
            reader: if matches!(reducer.aggregation, Aggregation::Count) {
                None
            } else {
                Some(PropertyReader::new(reducer.aggregation.property()))
            },
        })
        .collect()
}

/// What an event writes to a reducer's bucket.
#[derive(Clone, Debug)]
pub(crate) enum MatchValue {
    /// The event only counts.
    Count,
    Number(f64),
    /// `u:` and the hash of a unique value.
    Unique(String),
    /// A last reducer's entry parts: the timestamp and the value.
    Last(i64, f64),
}

impl MatchValue {
    pub(crate) fn to_arg(&self) -> String {
        match self {
            Self::Count => String::new(),
            Self::Number(value) => format_num(*value),
            Self::Unique(hash) => hash.clone(),
            Self::Last(at, value) => last_entry(*at, *value),
        }
    }
}

/// The reducers an event counts for, each with the event's value, or
/// nothing when it only counts. A unique reducer's value is `u:` and its
/// hash in hex, a last reducer's is `l:`, the event's timestamp and its
/// value.
pub(crate) fn match_event(
    matchers: &[ReducerMatcher],
    event: &Event,
) -> Result<Vec<(String, MatchValue)>, OutpostError> {
    let mut matches = Vec::new();
    for matcher in matchers {
        if !matcher.matcher.matches(event) {
            continue;
        }
        let func = matcher.reducer.aggregation.func();
        if func == "count" {
            matches.push((matcher.reducer.id.clone(), MatchValue::Count));
            continue;
        }
        let value =
            matcher.reader.as_ref().expect("property aggregations read a property").read(event);
        if func == "unique" {
            if let Some(hash) = hash_unique_value(&value) {
                matches.push((
                    matcher.reducer.id.clone(),
                    MatchValue::Unique(format!("u:{}", hex(&hash))),
                ));
            }
            continue;
        }
        // A value that is no number, a boolean among them, counts in no
        // property aggregation.
        let Some(number) = value.as_f64() else {
            continue;
        };
        if !number.is_finite() {
            return Err(OutpostError::NonFinite);
        }
        if func == "last" {
            matches.push((
                matcher.reducer.id.clone(),
                MatchValue::Last(microseconds(&event.timestamp), number),
            ));
        } else {
            matches.push((matcher.reducer.id.clone(), MatchValue::Number(number)));
        }
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use serde_json::json;

    use super::*;
    use crate::outpost::event::{Event, EventInput};

    fn event(name: &str, metadata: Value, at: &str) -> Event {
        EventInput {
            name: name.to_owned(),
            external_id: Some("event-1".to_owned()),
            customer_id: None,
            external_customer_id: Some("alice".to_owned()),
            timestamp: Some(at.to_owned()),
            metadata: metadata.as_object().cloned().unwrap_or_default(),
        }
        .parse()
        .expect("the fixture event parses")
    }

    fn tokens_reducer() -> Reducer {
        serde_json::from_value(json!({
            "id": "tokens",
            "kind": "usage",
            "meters": [{"id": "meter", "external_id": None::<String>, "is_current": true}],
            "filter": {"conjunction": "and", "clauses": []},
            "aggregation": {"func": "sum", "property": "tokens"},
        }))
        .expect("the fixture reducer parses")
    }

    #[test]
    fn unique_values_hash_as_polar_does() {
        // Upstream: sha256(b"s:ann")[:16] in hex.
        let expected = hex(&Sha256::digest(b"s:ann")[..16]);
        assert_eq!(hash_unique_value(&json!("ann")).map(|hash| hex(&hash)), Some(expected));
        assert_eq!(
            hash_unique_value(&json!(5)).map(|hash| hex(&hash)),
            hash_unique_value(&json!(5.0)).map(|hash| hex(&hash))
        );
        assert_eq!(
            hash_unique_value(&json!(0)).map(|hash| hex(&hash)),
            hash_unique_value(&json!(-0.0)).map(|hash| hex(&hash))
        );
        assert_eq!(hash_unique_value(&json!(null)), None);
    }

    #[test]
    fn bucket_starts_align_to_300s() {
        let timestamp: Timestamp =
            date(2026, 10, 12).at(12, 0, 4, 0).in_tz("UTC").expect("UTC is valid").into();
        assert_eq!(get_bucket_start(&timestamp) % BUCKET_SIZE, 0, "bucket starts align");
    }

    #[test]
    fn match_event_skips_irrelevant_reducers() {
        // The credit reducer's filter matches Polar's system events only.
        let credit: Reducer = serde_json::from_value(json!({
            "id": "credits-meter",
            "kind": "credit",
            "meters": [{"id": "meter", "external_id": None::<String>, "is_current": true}],
            "filter": {"conjunction": "and", "clauses": [
                {"property": "source", "operator": "eq", "value": "system"},
                {"property": "meter_id", "operator": "eq", "value": "meter"},
            ]},
            "aggregation": {"func": "sum", "property": "units"},
        }))
        .expect("the fixture reducer parses");
        let matchers = with_matchers(&[tokens_reducer(), credit]);
        let event = event("call", json!({"tokens": 7}), "2026-10-12T12:00:00Z");
        let matches = match_event(&matchers, &event).expect("matching does not fail");
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].0, "tokens");
        assert_eq!(matches[0].1.to_arg(), "7");
    }

    #[test]
    fn booleans_never_equal_numbers() {
        let clause: FilterClause = serde_json::from_value(json!({
            "property": "metadata.tokens", "operator": "eq", "value": 7,
        }))
        .expect("the fixture clause parses");
        let matcher = get_matcher(&FilterNode::Clause(clause));
        assert!(matcher.matches(&event("call", json!({"tokens": 7}), "2026-10-12T12:00:00Z")));
        assert!(!matcher.matches(&event("call", json!({"tokens": true}), "2026-10-12T12:00:00Z")));
        assert!(!matcher.matches(&event("call", json!({}), "2026-10-12T12:00:00Z")));
    }

    #[test]
    fn ordering_never_matches_across_types() {
        let clause: FilterClause = serde_json::from_value(json!({
            "property": "metadata.tokens", "operator": "gt", "value": 3,
        }))
        .expect("the fixture clause parses");
        let matcher = get_matcher(&FilterNode::Clause(clause));
        assert!(matcher.matches(&event("call", json!({"tokens": 4}), "2026-10-12T12:00:00Z")));
        assert!(!matcher.matches(&event("call", json!({"tokens": "4"}), "2026-10-12T12:00:00Z")));
    }
}
