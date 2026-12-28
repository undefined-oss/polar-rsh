//! Shared operations with typed paths and response bodies.

use std::path::{Component, Path};

use quote::ToTokens;

use super::operation_errors::ApiError;

mod fragments;
mod status_code;

pub struct OperationDefinition {
    pub name: String,
    pub description: Option<String>,
    pub path: String,
    pub parameters: Vec<PathParameter>,
    pub query: Option<super::operation_query::QueryConfig>,
    pub successes: Vec<SuccessResponse>,
    pub errors: Vec<ErrorResponse>,
    pub untyped_errors: Vec<u16>,
}

pub struct SuccessResponse {
    pub status: u16,
    pub description: Option<String>,
    pub body: ResponseBody,
}

pub enum ResponseBody {
    Json(String),
    Bytes { media_type: String },
    Empty,
}

pub enum PayloadMethod {
    Post,
    Patch,
    Put,
}

pub struct RequestPayload {
    pub rust_type: String,
    pub required: bool,
}

pub struct PathParameter {
    pub name: String,
    pub rust_name: String,
    pub rust_type: String,
    pub percent_encode: bool,
}

pub struct ErrorResponse {
    pub status: u16,
    pub error: ApiError,
}

fn syntax_error(error: syn::Error) -> rrgen::Error {
    rrgen::Error::Message(format!("invalid operation syntax: {error}"))
}

pub(super) fn generate_operation(
    staging_dir: &Path,
    module_path: &str,
    definition: OperationDefinition,
    request: Request,
) -> Result<rrgen::GenResult, rrgen::Error> {
    if !module_path.ends_with(".rs")
        || !Path::new(module_path).components().all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(rrgen::Error::Message("operations require a relative Rust file path".into()));
    }
    let fragment = fragments::Operation::new(definition, request)?;
    let mut file = syn::parse2(fragment.into_token_stream()).map_err(syntax_error)?;
    document_operation_items(&mut file, module_path);
    let mut tera = tera::Tera::default();
    tera.autoescape_on(vec![]);
    rrgen::RRgen::with_working_dir(staging_dir).add_template_engine(tera).generate(
        include_str!("../../templates/operation.rs.tera"),
        &serde_json::json!({"module_path": serde_json::to_string(module_path)?, "declarations": super::format_rust(file), "docs": super::submodule_docs(module_path, "operation")}),
    )
}

pub(super) enum Request {
    Bodyless(super::bodyless_operation::BodylessMethod),
    Json { method: PayloadMethod, payload: RequestPayload },
    Form { method: PayloadMethod, payload: RequestPayload },
    List(super::list_operation::ListConfig),
}

/// Document the operation's parameter and error types, which have no schema
/// description of their own.
fn document_operation_items(file: &mut syn::File, module_path: &str) {
    let resource = super::owning_resource(module_path);
    let method = std::path::Path::new(module_path)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    for item in &mut file.items {
        let (ident, attrs) = match item {
            syn::Item::Struct(item) => (&item.ident, &mut item.attrs),
            syn::Item::Enum(item) => (&item.ident, &mut item.attrs),
            _ => continue,
        };
        if attrs.iter().any(|attr| attr.meta.path().is_ident("doc")) {
            continue;
        }
        let doc = match ident.to_string() {
            name if name.ends_with("Params") => {
                format!(
                    "Parameters accepted by the `{method}` operation on the `{resource}` resource."
                )
            }
            name if name.ends_with("Error") => {
                format!("Errors returned by the `{method}` operation on the `{resource}` resource.")
            }
            _ => continue,
        };
        attrs.insert(0, syn::parse_quote!(#[doc = #doc]));
    }
}

#[cfg(test)]
pub(super) mod test_support {
    use super::*;
    use crate::templates::operation_query::{QueryEncoding, QueryField};

    pub(crate) fn definition(name: &str, path: &str, body: ResponseBody) -> OperationDefinition {
        OperationDefinition {
            name: name.into(),
            description: None,
            path: path.into(),
            parameters: vec![],
            query: None,
            successes: vec![SuccessResponse { status: 200, description: None, body }],
            errors: vec![],
            untyped_errors: vec![],
        }
    }

    pub(crate) fn api_error(variant: &str, payload_type: &str) -> ApiError {
        ApiError {
            variant: variant.into(),
            payload_type: payload_type.into(),
            description: Some(format!("The API returned {variant}.")),
            message: variant.into(),
        }
    }

    pub(crate) fn query_field(name: &str, rust_type: &str) -> QueryField {
        QueryField {
            rust_name: name.into(),
            wire_name: name.into(),
            rust_type: rust_type.into(),
            description: None,
            encoding: QueryEncoding::Scalar,
            deprecated: false,
            required: false,
        }
    }
}
