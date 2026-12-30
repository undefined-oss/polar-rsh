//! The event metadata: the types a track call carries, the schemas a
//! config declares for them, and the ingest function that delivers a
//! batch to Polar's `/v1/events/ingest` and classifies the answer.
//!
//! A port of upstream's `metering/event.ts`. The schema validation is
//! caller-supplied — the config declares an event's name and a validator
//! for its metadata, and the metering client applies it before the event
//! goes anywhere.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::errors::MeteringError;
use crate::outpost::EventInput;

/// The well-known `_cost` metadata: what one event cost.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CostMetadata {
    pub amount: Value,
    pub currency: String,
}

/// The well-known `_llm` metadata: what one LLM call spent.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct LlmMetadata {
    pub vendor: String,
    pub model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
    pub input_tokens: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_input_tokens: Option<i64>,
    pub output_tokens: i64,
    pub total_tokens: i64,
}

/// One issue a schema's validation found in an event's metadata.
#[derive(Debug, Clone)]
pub struct SchemaIssue {
    /// The metadata path the issue names, as the schema reports it.
    pub path: Vec<String>,
    /// The schema's message.
    pub message: String,
}

/// What a schema's validation says about an event's metadata.
pub type SchemaResult = Result<Map<String, Value>, Vec<SchemaIssue>>;

/// The validator a config declares for one event's metadata: takes the
/// metadata the caller sent, returns the validated metadata the event
/// carries, or the issues that stopped it.
pub trait EventSchema: Send + Sync {
    fn validate(&self, metadata: &Map<String, Value>) -> SchemaResult;
}

/// The events a config declares, by name, with the schema each one's
/// metadata carries.
pub type EventSchemas = HashMap<String, std::sync::Arc<dyn EventSchema>>;

/// The event with the metadata its schema in the config outputs. An event
/// the config doesn't declare passes through untouched.
///
/// # Errors
/// Returns [`MeteringError::InvalidEvent`] when the metadata doesn't match
/// the event's schema.
pub fn parse_event_metadata(
    schemas: &EventSchemas,
    event: &EventInput,
) -> Result<EventInput, MeteringError> {
    let Some(schema) = schemas.get(&event.name) else {
        return Ok(event.clone());
    };
    let metadata = if event.metadata.is_empty() { Map::new() } else { event.metadata.clone() };
    match schema.validate(&metadata) {
        Ok(validated) => {
            let mut event = event.clone();
            event.metadata = validated;
            Ok(event)
        }
        Err(issues) => {
            let details: Vec<String> = issues
                .iter()
                .map(|issue| format!("{}: {}", issue.path.join("."), issue.message))
                .collect();
            Err(MeteringError::InvalidEvent(format!("{}: {}", event.name, details.join("; "))))
        }
    }
}

/// The indexes of the events Polar's validation refuses, when each of its
/// errors names one. A 422 body like
/// `{"detail": [{"loc": ["body", "events", 0, ...]}, ...]}` says the
/// event at position 0 is invalid.
pub fn refused_indexes(status: u16, body: &[u8], batch_size: usize) -> Option<Vec<usize>> {
    if status != 422 {
        return None;
    }
    let parsed: Value = serde_json::from_slice(body).ok()?;
    let detail = parsed.get("detail")?.as_array()?;
    let mut indexes = Vec::new();
    for error in detail {
        let loc = error.get("loc")?.as_array()?;
        // The first three names are "body", "events", and the index.
        if loc.len() < 3 {
            return None;
        }
        if loc[0] != "body" || loc[1] != "events" {
            return None;
        }
        let index = loc[2].as_u64()? as usize;
        if index >= batch_size {
            return None;
        }
        indexes.push(index);
    }
    if indexes.is_empty() { None } else { Some(indexes) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A schema that requires a `tokens` key and rejects everything else.
    struct TokensSchema;

    impl EventSchema for TokensSchema {
        fn validate(&self, metadata: &Map<String, Value>) -> SchemaResult {
            match metadata.get("tokens") {
                Some(Value::Number(tokens)) => {
                    let mut validated = Map::new();
                    validated.insert("tokens".into(), Value::Number(tokens.clone()));
                    Ok(validated)
                }
                Some(_) => Err(vec![SchemaIssue {
                    path: vec!["tokens".into()],
                    message: "must be a number".into(),
                }]),
                None => Err(vec![SchemaIssue {
                    path: vec!["tokens".into()],
                    message: "required".into(),
                }]),
            }
        }
    }

    #[test]
    fn the_schema_passes_valid_metadata_through() {
        let mut schemas = EventSchemas::new();
        schemas.insert("call".into(), std::sync::Arc::new(TokensSchema));
        let event = EventInput {
            name: "call".into(),
            external_id: Some("event-1".into()),
            customer_id: None,
            external_customer_id: Some("alice".into()),
            timestamp: None,
            metadata: {
                let mut map = Map::new();
                map.insert("tokens".into(), Value::from(42));
                map
            },
        };
        let parsed = parse_event_metadata(&schemas, &event).expect("the metadata matches");
        assert_eq!(parsed.metadata.get("tokens"), Some(&Value::from(42)));
    }

    #[test]
    fn the_schema_rejects_invalid_metadata() {
        let mut schemas = EventSchemas::new();
        schemas.insert("call".into(), std::sync::Arc::new(TokensSchema));
        let event = EventInput {
            name: "call".into(),
            external_id: Some("event-1".into()),
            customer_id: None,
            external_customer_id: Some("alice".into()),
            timestamp: None,
            metadata: Map::new(),
        };
        let error = parse_event_metadata(&schemas, &event).expect_err("the metadata is missing");
        assert!(error.to_string().contains("tokens"));
        assert!(error.to_string().contains("required"));
    }

    #[test]
    fn the_schema_passes_an_undeclared_event_through() {
        let schemas = EventSchemas::new();
        let event = EventInput {
            name: "anything".into(),
            external_id: Some("event-1".into()),
            customer_id: None,
            external_customer_id: Some("alice".into()),
            timestamp: None,
            metadata: Map::new(),
        };
        let parsed = parse_event_metadata(&schemas, &event).expect("undeclared events pass");
        assert_eq!(parsed.name, "anything");
    }

    #[test]
    fn the_refused_indexes_parse_a_422_body() {
        let body = br#"{"detail": [{"loc": ["body", "events", 0, "external_id"], "msg": "field required"}, {"loc": ["body", "events", 2, "name"], "msg": "field required"}]}"#;
        let indexes = refused_indexes(422, body, 3);
        assert_eq!(indexes, Some(vec![0, 2]));
    }

    #[test]
    fn the_refused_indexes_reject_a_non_422() {
        assert_eq!(refused_indexes(400, b"{}", 3), None);
        assert_eq!(refused_indexes(429, b"{}", 3), None);
    }

    #[test]
    fn the_refused_indexes_reject_an_unparseable_body() {
        assert_eq!(refused_indexes(422, b"not json", 3), None);
        // A body whose loc doesn't name events.
        let body = br#"{"detail": [{"loc": ["query", "something"]}]}"#;
        assert_eq!(refused_indexes(422, body, 3), None);
    }
}
