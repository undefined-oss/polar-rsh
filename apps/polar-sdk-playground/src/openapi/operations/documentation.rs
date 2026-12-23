//! Keep operation builder and resource method documentation consistent.

use std::collections::BTreeSet;

use serde_json::Value;

pub(super) fn description(operation: &Value, document: &Value) -> Option<String> {
    let mut description = ["description", "summary"]
        .into_iter()
        .filter_map(|key| operation.get(key).and_then(Value::as_str))
        .find(|text| !text.trim().is_empty())
        .unwrap_or_default()
        .to_owned();

    // Polar already documents scopes in most descriptions. Preserve that
    // section, including its wording, instead of emitting it twice.
    if !description.lines().any(|line| line.trim_start().starts_with("**Scopes**:")) {
        // An explicit operation security array overrides the document default,
        // including an empty array. Token schemes often repeat the same scopes.
        let scopes: BTreeSet<_> = operation
            .get("security")
            .or_else(|| document.get("security"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object)
            .flat_map(|requirement| requirement.values())
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !scopes.is_empty() {
            push_section(&mut description, &scopes_section(scopes));
        }
    }
    push_section(&mut description, &mint_callout(operation));
    push_section(&mut description, &token_subjects(operation));
    push_section(&mut description, &attributes(operation));

    (!description.is_empty()).then_some(description)
}

fn scopes_section(scopes: BTreeSet<&str>) -> String {
    format!(
        "**Scopes**: {}",
        scopes.into_iter().map(|scope| format!("`{scope}`")).collect::<Vec<_>>().join(" ")
    )
}

/// The token subjects allowed to call the operation, such as `User` or
/// `Organization`, from `x-polar-allowed-subjects`.
fn token_subjects(operation: &Value) -> String {
    let subjects: BTreeSet<_> = operation
        .get("x-polar-allowed-subjects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if subjects.is_empty() {
        return String::new();
    }
    format!(
        "**Token subjects**: {}",
        subjects.into_iter().map(|subject| format!("`{subject}`")).collect::<Vec<_>>().join(" ")
    )
}

/// Behavioral properties from `x-tool-annotations`: read-only, idempotent,
/// destructive, and open-world operations.
fn attributes(operation: &Value) -> String {
    const LABELS: [(&str, &str); 4] = [
        ("read_only", "read-only"),
        ("idempotent", "idempotent"),
        ("destructive", "destructive"),
        ("open_world", "open-world"),
    ];
    let annotations: BTreeSet<_> = operation
        .get("x-tool-annotations")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let labels: BTreeSet<_> = LABELS
        .iter()
        .filter(|(annotation, _)| annotations.contains(*annotation))
        .map(|(_, label)| *label)
        .collect();
    if labels.is_empty() {
        return String::new();
    }
    format!("**Attributes**: {}", labels.into_iter().collect::<Vec<_>>().join(", "))
}

/// The operation's documentation callout, recorded as Mintlify markup in
/// `x-mint`. Convert it into a Markdown blockquote and absolutize the
/// site-relative documentation links so they resolve from docs.rs.
fn mint_callout(operation: &Value) -> String {
    let Some(content) = operation.pointer("/x-mint/content").and_then(Value::as_str) else {
        return String::new();
    };
    for tag in ["Note", "Tip", "Warning"] {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let Some(body) = content.strip_prefix(&open).and_then(|body| body.strip_suffix(&close))
        else {
            continue;
        };
        let mut callout = String::new();
        for (index, line) in body.trim().lines().enumerate() {
            let line = line.trim();
            if index == 0 {
                callout.push_str(&format!("> **{tag}**: {}", absolutize(line)));
            } else if line.is_empty() {
                callout.push_str("\n>");
            } else {
                callout.push_str(&format!("\n> {}", absolutize(line)));
            }
        }
        return callout;
    }
    // Unknown callout markup stays out of the docs rather than rendering raw
    // HTML in a doc comment.
    String::new()
}

/// Rewrite site-relative Markdown links to the published documentation site.
fn absolutize(line: &str) -> String {
    line.replace("](/", "](https://docs.polar.sh/")
}

fn push_section(description: &mut String, section: &str) {
    if section.is_empty() {
        return;
    }
    if !description.is_empty() {
        description.push_str("\n\n");
    }
    description.push_str(section);
}
