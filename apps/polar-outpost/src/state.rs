//! A customer's reducer state as Redis holds it, and what a read adds up.

use std::collections::BTreeMap;

use crate::{
    errors::OutpostError,
    reducer::{BucketStatistics, Reducer},
};

/// A customer's state for one reducer.
#[derive(Clone, Debug, Default)]
pub struct ReducerState {
    /// `None` while Polar has not sent a snapshot yet.
    pub cold_until: Option<i64>,
    /// Polar's totals, covering the buckets before `cold_until`.
    pub cold: BucketStatistics,
    /// The local buckets Polar has not sealed yet.
    pub buckets: BTreeMap<i64, BucketStatistics>,
    /// The part of each bucket Polar has not confirmed yet.
    pub pending: BTreeMap<i64, BucketStatistics>,
    /// The pull's reset count when Polar last answered for it.
    pub confirmed_after_resets: Option<i64>,
    /// Whether the customer is billed on this reducer's meter version.
    pub is_billed: bool,
    /// A unique reducer's distinct values, as Redis counts them on a read.
    pub unique: i64,
}

#[derive(Clone, Copy)]
enum Group {
    Cold,
    Bucket(i64),
    Pending(i64),
}

/// A stored number: integers stay integers, the rest are floats.
fn number(value: &str) -> Result<f64, OutpostError> {
    let parsed = value.parse::<f64>().map_err(|_| {
        OutpostError::Redis(format!("Stored aggregation value is not a number: {value}"))
    })?;
    if !parsed.is_finite() {
        return Err(OutpostError::NonFinite);
    }
    Ok(parsed)
}

/// The later of two last entries: the greatest timestamp wins, the
/// greatest value on a tie.
fn later_entry(current: (i64, f64), entry: (i64, f64)) -> (i64, f64) {
    if entry.0 > current.0 || (entry.0 == current.0 && entry.1 > current.1) {
        entry
    } else {
        current
    }
}

/// A stored last reducer's entry: its event's timestamp and its value.
fn last_statistic(value: &str) -> Result<(i64, f64), OutpostError> {
    let malformed = || OutpostError::Redis(format!("Stored last entry is malformed: {value}"));
    let value = value.strip_prefix("l:").ok_or_else(malformed)?;
    let (at, last) = value.split_once(':').ok_or_else(malformed)?;
    Ok((at.parse::<i64>().map_err(|error| OutpostError::Redis(error.to_string()))?, number(last)?))
}

/// The state a read's kept fields hold. The fields each
/// `<group>:<statistic>` writes to, by group: `cold` and every
/// `bucket:<start>` or `pending:<start>` seen so far.
pub(crate) fn decode_state(values: &[String]) -> Result<ReducerState, OutpostError> {
    let mut state = ReducerState::default();
    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    groups.insert("cold".to_owned(), Group::Cold);
    let mut fields = values.iter();
    while let (Some(field), Some(value)) = (fields.next(), fields.next()) {
        let Some((group, statistic)) = field.rsplit_once(':') else {
            match field.as_str() {
                "cold_until" => {
                    state.cold_until = Some(
                        value
                            .parse::<i64>()
                            .map_err(|error| OutpostError::Redis(error.to_string()))?,
                    )
                }
                "reset" => {
                    state.confirmed_after_resets = Some(
                        value
                            .parse::<i64>()
                            .map_err(|error| OutpostError::Redis(error.to_string()))?,
                    )
                }
                "is_billed" => state.is_billed = value == "1",
                "unique" => {
                    state.unique = value
                        .parse::<i64>()
                        .map_err(|error| OutpostError::Redis(error.to_string()))?
                }
                _ => {}
            }
            continue;
        };
        let bucket = match groups.get(group) {
            Some(bucket) => *bucket,
            None => {
                let (kind, timestamp) = group.split_once(':').ok_or_else(|| {
                    OutpostError::Redis(format!("Malformed state field: {field}"))
                })?;
                if kind == "invalid" {
                    return Err(OutpostError::NotReadyExtremum);
                }
                let bucket = match kind {
                    "bucket" | "pending" => {
                        let start: i64 = timestamp
                            .parse::<i64>()
                            .map_err(|error| OutpostError::Redis(error.to_string()))?;
                        if kind == "bucket" {
                            state.buckets.insert(start, BucketStatistics::default());
                            Group::Bucket(start)
                        } else {
                            state.pending.insert(start, BucketStatistics::default());
                            Group::Pending(start)
                        }
                    }
                    // Unique hashes, among others, a read does not add up.
                    _ => continue,
                };
                groups.insert(group.to_owned(), bucket);
                bucket
            }
        };
        let statistics = match bucket {
            Group::Cold => &mut state.cold,
            Group::Bucket(start) => &mut state.buckets.get_mut(&start).expect("inserted above"),
            Group::Pending(start) => &mut state.pending.get_mut(&start).expect("inserted above"),
        };
        match statistic {
            "count" => {
                statistics.count =
                    value.parse::<i64>().map_err(|error| OutpostError::Redis(error.to_string()))?
            }
            "sum" => statistics.sum = number(value)?,
            "min" | "max" => {
                let parsed = number(value)?;
                match statistic {
                    "min" => statistics.min = Some(parsed),
                    _ => statistics.max = Some(parsed),
                }
            }
            "last" => statistics.last = Some(last_statistic(value)?),
            // Unique hash fields, among others, a read does not add up.
            _ => {}
        }
    }
    Ok(state)
}

/// Polar's totals cover the cold buckets: the local read adds what Polar has
/// not confirmed in them, and every local event in the buckets Polar has not
/// sealed yet.
pub(crate) fn consumed_units(state: &ReducerState, func: &str) -> Result<f64, OutpostError> {
    if func == "unique" {
        return Ok(state.unique as f64);
    }
    let cold_until = state.cold_until.expect("a ready state holds its cutoff");
    let mut count = state.cold.count;
    let mut total = state.cold.sum;
    let mut low = state.cold.min;
    let mut high = state.cold.max;
    let mut last = state.cold.last;
    let mut parts = state
        .pending
        .iter()
        .filter(|(start, _)| **start < cold_until)
        .map(|(_, statistics)| statistics)
        .chain(
            state
                .buckets
                .iter()
                .filter(|(start, _)| **start >= cold_until)
                .map(|(_, statistics)| statistics),
        );
    for statistics in parts.by_ref() {
        count += statistics.count;
        total += statistics.sum;
        if let Some(min) = statistics.min {
            low = Some(low.map_or(min, |current| current.min(min)));
        }
        if let Some(max) = statistics.max {
            high = Some(high.map_or(max, |current| current.max(max)));
        }
        if let Some(entry) = statistics.last {
            last = Some(last.map_or(entry, |current| later_entry(current, entry)));
        }
    }
    let total = BucketStatistics { count, sum: total, min: low, max: high, last };
    if !total.sum.is_finite() {
        return Err(OutpostError::NonFinite);
    }
    total.quantity(func)
}

/// The statistics a reducer's quantity adds up: all a read needs of its
/// state.
pub(crate) fn statistics_of(reducer: &Reducer) -> String {
    match reducer.aggregation.func() {
        "avg" => "sum,count".to_owned(),
        "unique" => "u".to_owned(),
        other => other.to_owned(),
    }
}

/// A customer's state for one reducer is `None` while Polar does not know
/// the customer: both serve a read.
pub(crate) fn is_ready(state: &Option<ReducerState>) -> bool {
    match state {
        None => true,
        Some(state) => state.cold_until.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(pairs: &[(&str, &str)]) -> Vec<String> {
        pairs.iter().flat_map(|(field, value)| [(*field).to_owned(), (*value).to_owned()]).collect()
    }

    #[test]
    fn decode_state_reads_the_kept_fields() {
        let state = decode_state(&fields(&[
            ("cold_until", "1791806700000000"),
            ("cold:count", "1"),
            ("cold:sum", "7"),
            ("cold:min", "7"),
            ("cold:max", "7"),
            ("bucket:1791806700000000:count", "3"),
            ("bucket:1791806700000000:sum", "5.5"),
            ("pending:1791806700000000:count", "2"),
            ("pending:1791806700000000:sum", "4"),
            ("is_billed", "1"),
            ("unique", "0"),
            ("cold:u:0123", "1"),
        ]))
        .expect("the fixture fields decode");
        assert_eq!(state.cold_until, Some(1_791_806_700_000_000));
        assert_eq!(state.cold.count, 1);
        assert_eq!(state.cold.sum, 7.0);
        assert!(state.is_billed);
        assert_eq!(state.buckets.len(), 1);
        assert_eq!(state.pending.len(), 1);
        // Hot buckets add on top of Polar's totals.
        assert_eq!(consumed_units(&state, "sum").expect("sums are finite"), 7.0 + 5.5);
        assert_eq!(consumed_units(&state, "count").expect("sums are finite"), 4.0);
    }

    #[test]
    fn decode_state_counts_the_pending_part_of_cold_buckets() {
        let state = decode_state(&fields(&[
            ("cold_until", "1791806700000000"),
            ("cold:count", "1"),
            ("cold:sum", "7"),
            // A cold bucket: only its pending part adds to the read.
            ("bucket:1791806400000000:count", "9"),
            ("bucket:1791806400000000:sum", "100"),
            ("pending:1791806400000000:count", "2"),
            ("pending:1791806400000000:sum", "4"),
        ]))
        .expect("the fixture fields decode");
        assert_eq!(consumed_units(&state, "sum").expect("sums are finite"), 11.0);
    }

    #[test]
    fn decode_state_rejects_an_unconfirmed_extremum() {
        let error = decode_state(&fields(&[
            ("cold_until", "1791806700000000"),
            ("invalid:1791806400000000:min", "1"),
        ]))
        .expect_err("an unconfirmed extremum is not readable");
        assert_eq!(error, OutpostError::NotReadyExtremum);
    }
}
