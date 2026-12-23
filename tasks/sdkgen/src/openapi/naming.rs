//! Derive SDK names from operation IDs the way Polar's own generator does:
//! the leading `:`-separated segments name the service (and the SDK resource
//! module) and the final segment names the method. The former
//! `x-speakeasy-group` and `x-speakeasy-name-override` extensions were
//! projections of the same operation IDs, so deriving from the IDs alone
//! reproduces the previous naming.

use heck::{ToSnakeCase, ToUpperCamelCase};
use serde_json::Value;

/// Names derived from one `operationId` such as
/// `customer_portal:orders:list`.
#[derive(Debug)]
pub struct OperationNaming {
    /// Rust module path of the owning resource, `customer_portal::orders`.
    pub module_domain: String,
    /// Domain that owns the operation's schemas, `orders`. The customer
    /// portal is a namespace over regular resources rather than a domain of
    /// its own, so its leading segment is dropped and portal operations
    /// reuse the underlying domain's models instead of forking them.
    pub schema_domain: String,
    /// Camel-case prefix for operation-specific type names,
    /// `CustomerPortalOrders`.
    pub type_prefix: String,
    /// Snake-case method name, `list`.
    pub method: String,
}

/// Parse an operation ID into its service path and method name.
pub fn parse_operation_id(operation_id: &str) -> Result<OperationNaming, String> {
    let mut segments = operation_id.split(':').collect::<Vec<_>>();
    let Some(method) = segments.pop().filter(|method| !method.is_empty()) else {
        return Err(format!("operation ID `{operation_id}` has no method segment"));
    };
    if segments.is_empty() || segments.iter().any(|segment| segment.is_empty()) {
        return Err(format!("operation ID `{operation_id}` has no service segments"));
    }
    let method = method.to_snake_case();
    syn::parse_str::<syn::Ident>(&method).map_err(|cause| {
        format!("operation ID `{operation_id}` has an invalid method name: {cause}")
    })?;
    let module_segments = segments
        .iter()
        .map(|segment| {
            let segment = segment.to_snake_case();
            syn::parse_str::<syn::Ident>(&segment).map_err(|cause| {
                format!("operation ID `{operation_id}` has an invalid service segment: {cause}")
            })?;
            Ok(segment)
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut schema_segments = module_segments.as_slice();
    if schema_segments.first().is_some_and(|segment| segment == "customer_portal") {
        schema_segments = &schema_segments[1..];
    }
    Ok(OperationNaming {
        module_domain: module_segments.join("::"),
        schema_domain: schema_segments
            .first()
            .cloned()
            .unwrap_or_else(|| module_segments[0].clone()),
        type_prefix: segments.iter().map(|segment| segment.to_upper_camel_case()).collect(),
        method,
    })
}

/// Operations tagged `private` are excluded from the SDK, matching Polar's
/// own generator.
pub fn is_private(tags: &[String]) -> bool {
    tags.iter().any(|tag| tag == "private")
}

/// Raw-JSON variant of [`is_private`] for collectors that walk the document.
pub fn is_private_value(operation: &Value) -> bool {
    operation
        .get("tags")
        .and_then(Value::as_array)
        .is_some_and(|tags| tags.iter().any(|tag| tag.as_str() == Some("private")))
}
