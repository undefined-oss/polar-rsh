//! Track schema usage through operation and webhook references.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{ConversionError, naming};

pub struct SchemaDomains {
    pub active: BTreeMap<String, BTreeSet<String>>,
}

pub fn schema_domains(spec: &oas3::Spec) -> Result<SchemaDomains, ConversionError> {
    let document = serde_json::to_value(spec).map_err(|cause| fail(cause.to_string()))?;
    let mut usage = BTreeMap::new();
    for (path, item) in spec.paths.iter().flatten() {
        for (method, operation) in item.methods() {
            if naming::is_private(&operation.tags) {
                continue;
            }
            let Some(operation_id) = operation.operation_id.as_deref() else {
                return Err(fail(format!("{method:?} {path}: missing operationId")));
            };
            let names = naming::parse_operation_id(operation_id)
                .map_err(|message| fail(format!("{method:?} {path}: {message}")))?;
            // Nested services such as customers:members belong to the
            // customers domain, and the customer portal namespace reuses the
            // underlying domains instead of forking their models.
            let domain = names.schema_domain;
            let operation =
                serde_json::to_value(operation).map_err(|cause| fail(cause.to_string()))?;
            let parameters =
                serde_json::to_value(&item.parameters).map_err(|cause| fail(cause.to_string()))?;
            let mut visited = BTreeSet::new();
            visit(&operation, &document, &domain, &mut visited, &mut usage)?;
            visit(&parameters, &document, &domain, &mut visited, &mut usage)?;
        }
    }
    if let Some(webhooks) = document.get("webhooks") {
        let mut webhook_usage = BTreeMap::new();
        visit(webhooks, &document, "webhooks", &mut BTreeSet::new(), &mut webhook_usage)?;
        // Webhook envelopes belong to webhooks; their data reuses the owning
        // API domain's models instead of moving those models to common.
        for (schema, domains) in webhook_usage {
            usage.entry(schema).or_insert(domains);
        }
    }
    Ok(SchemaDomains { active: usage })
}

fn visit(
    value: &Value,
    document: &Value,
    domain: &str,
    visited: &mut BTreeSet<String>,
    usage: &mut BTreeMap<String, BTreeSet<String>>,
) -> Result<(), ConversionError> {
    match value {
        Value::Object(object) => {
            if let Some(reference) = object.get("$ref").and_then(Value::as_str) {
                if visited.insert(reference.to_owned()) {
                    let pointer = reference.strip_prefix('#').ok_or_else(|| {
                        fail(format!("external reference is unsupported: {reference}"))
                    })?;
                    let target = document
                        .pointer(pointer)
                        .ok_or_else(|| fail(format!("unresolved reference: {reference}")))?;
                    if let Some(name) = pointer.strip_prefix("/components/schemas/") {
                        if !name.contains('/') {
                            let name = name.replace("~1", "/").replace("~0", "~");
                            usage.entry(name).or_default().insert(domain.to_owned());
                        }
                    }
                    visit(target, document, domain, visited, usage)?;
                }
            }
            for (key, child) in object {
                // Map entries are names, including `enum` properties and
                // `default` responses.
                if matches!(key.as_str(), "properties" | "patternProperties" | "responses") {
                    if let Value::Object(entries) = child {
                        for entry in entries.values() {
                            visit(entry, document, domain, visited, usage)?;
                        }
                        continue;
                    }
                }
                // Example payloads and tooling metadata do not establish type
                // ownership.
                if matches!(key.as_str(), "example" | "examples" | "default" | "enum")
                    || (key.starts_with("x-") && key != "x-polar-pagination")
                {
                    continue;
                }
                visit(child, document, domain, visited, usage)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                visit(value, document, domain, visited, usage)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn fail(message: String) -> ConversionError {
    ConversionError::InvalidDomain { message }
}
