//! Model declarations from resolved names, types, and field presence rules.
//! Additional properties are captured only when explicitly allowed by the
//! schema.

use std::{
    collections::BTreeSet,
    path::{Component, Path},
};

use quote::quote;

mod fragments;
use fragments::{FieldFragment, ModelFragment};

const TEMPLATE: &str = include_str!("../../templates/models.rs.tera");

pub struct Model {
    pub name: String,
    pub description: Option<String>,
    pub fields: Vec<Field>,
    pub derive_default: bool,
    pub derive_error: bool,
    pub additional_properties: Option<AdditionalProperties>,
}

pub struct AdditionalProperties {
    pub rust_name: String,
    pub rust_type: String,
}

/// `rust_type` is the resolved underlying type, without the presence wrapper.
/// Names and type paths are resolved before emission; wire names remain
/// unchanged.
pub struct Field {
    pub rust_name: String,
    pub wire_name: String,
    pub rust_type: String,
    pub description: Option<String>,
    pub required: bool,
    pub nullable: bool,
    /// The schema fixes this field to a single literal value.
    pub constant: bool,
}

fn syntax_error(error: syn::Error) -> rrgen::Error {
    rrgen::Error::Message(format!("invalid model syntax: {error}"))
}

pub(super) fn field_declarations(
    fields: Vec<Field>,
) -> Result<proc_macro2::TokenStream, rrgen::Error> {
    let fields = fields.into_iter().map(FieldFragment::try_from).collect::<Result<Vec<_>, _>>()?;
    let fields = fields.iter().map(|field| field.declaration(false));
    Ok(quote!(#(#fields)*))
}

/// Emit model declarations into staging; shared helpers are generated
/// separately. `module_path` is a relative Rust file path, such as
/// `models/organization/types.rs`.
pub fn generate_models(
    staging_dir: &Path,
    module_path: &str,
    mut models: Vec<Model>,
) -> Result<(), rrgen::Error> {
    if !module_path.ends_with(".rs")
        || module_path == "common/serde_helpers.rs"
        || !Path::new(module_path).components().all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(rrgen::Error::Message(
            "models require a relative Rust file path distinct from the Serde helpers".into(),
        ));
    }
    models.sort_by(|a, b| a.name.cmp(&b.name));
    // Types without a schema description get a resource-scoped
    // fallback line so every public item is documented.
    for definition in &mut models {
        if definition.description.as_deref().is_none_or(str::is_empty) {
            definition.description = Some(super::type_fallback_doc(module_path, "model"));
        }
    }
    let declarations =
        models.into_iter().map(ModelFragment::try_from).collect::<Result<Vec<_>, _>>()?;
    let mut names = BTreeSet::new();
    for declaration in &declarations {
        for name in std::iter::once(declaration.name.clone()).chain(declaration.required_name()) {
            let name = name.to_string().trim_start_matches("r#").to_owned();
            if !names.insert(name.clone()) {
                return Err(rrgen::Error::Message(format!(
                    "duplicate generated model name: {name}"
                )));
            }
        }
    }
    let file: syn::File = syn::parse2(quote!(#(#declarations)*)).map_err(syntax_error)?;
    let mut tera = tera::Tera::default();
    tera.autoescape_on(vec![]);
    let generator = rrgen::RRgen::with_working_dir(staging_dir).add_template_engine(tera);
    generator.generate(
        TEMPLATE,
        &serde_json::json!({
            // rrgen's frontmatter is YAML; quote the destination independently of Rust syntax.
            "module_path": serde_json::to_string(module_path)?,
            "declarations": super::format_rust(file),
            "docs": super::submodule_docs(module_path, "types"),
        }),
    )?;
    Ok(())
}
