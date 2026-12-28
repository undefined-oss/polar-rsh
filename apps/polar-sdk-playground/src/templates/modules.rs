//! Module declarations for the generated files, plus the version library
//! root with its resource index.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
};

use quote::quote;

use super::resource::{Resource, resource_tokens};

/// A top-level module of a version, declared in its `mod.rs` and listed in
/// the version documentation's resource index.
pub struct LibraryModule {
    pub name: String,
    /// One-line summary for the index.
    pub doc: String,
    /// Facade type linked from the index, when the module is a resource.
    pub facade: Option<String>,
}

/// Data-only modules keep their types under their own name: the resource
/// page stays focused on the facade, its operations, and their types.
/// Operation modules and the webhook entry modules are re-exported at the
/// resource root instead.
const DATA_MODULES: [&str; 7] =
    ["types", "enums", "newtypes", "unions", "aliases", "ids", "serde_helpers"];

pub fn generate_modules(
    staging_dir: &Path,
    files: &BTreeSet<String>,
    mut resources: BTreeMap<String, Resource>,
) -> Result<Vec<LibraryModule>, rrgen::Error> {
    let mut modules: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    let mut declarations = BTreeMap::new();
    let mut root_files = BTreeSet::new();
    for file in files {
        let path = Path::new(file);
        if path.is_absolute()
            || path.extension().and_then(|value| value.to_str()) != Some("rs")
            || path.file_name().and_then(|value| value.to_str()) == Some("mod.rs")
            || path.file_name().and_then(|value| value.to_str()) == Some("lib.rs")
            || !path.components().all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(rrgen::Error::Message(format!("invalid model module file: {file}")));
        }
        let Some(parent) = path.parent() else {
            return Err(rrgen::Error::Message(format!("invalid model module file: {file}")));
        };
        if parent.as_os_str().is_empty() {
            root_files.insert(path.file_stem().unwrap().to_str().unwrap().to_owned());
            continue;
        }
        let mut child = path.to_path_buf();
        let mut name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        while let Some(parent) = child.parent() {
            if parent.as_os_str().is_empty() {
                break;
            }
            let key = (parent.to_path_buf(), name.clone());
            if declarations.insert(key, child.clone()).is_some_and(|previous| previous != child) {
                return Err(rrgen::Error::Message(format!("conflicting module paths for {name}")));
            }
            modules.entry(parent.to_path_buf()).or_default().insert(name);
            name = parent.file_name().unwrap().to_str().unwrap().to_owned();
            child = parent.to_path_buf();
        }
    }
    let mut tera = tera::Tera::default();
    tera.autoescape_on(vec![]);
    let generator = rrgen::RRgen::with_working_dir(staging_dir).add_template_engine(tera);
    if let Some(module) = resources.keys().find(|module| {
        !modules.keys().any(|directory| directory.with_extension("rs") == Path::new(module))
    }) {
        return Err(rrgen::Error::Message(format!("resource has no domain modules: {module}")));
    }
    let resource_names: BTreeMap<_, _> = resources
        .iter()
        .map(|(path, resource)| (PathBuf::from(path), resource.name.clone()))
        .collect();
    let mut library = BTreeMap::new();
    for (directory, names) in modules {
        let module_path = directory.with_extension("rs");
        let entry = resources.remove(module_path.to_str().unwrap());
        let docs = match &entry {
            Some(resource) => resource_module_docs(&directory, resource),
            None => data_module_docs(&directory),
        };
        let resource = entry.map(resource_tokens).transpose()?;
        let names = names
            .iter()
            .map(|name| syn::parse_str::<syn::Ident>(name))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|cause| rrgen::Error::Message(format!("invalid module name: {cause}")))?;
        let exports: Vec<_> = names
            .iter()
            .filter(|name| !DATA_MODULES.contains(&name.to_string().as_str()))
            .map(|name| {
                let child = directory.join(name.to_string()).with_extension("rs");
                if let Some(resource) = resource_names.get(&child) {
                    let resource = syn::parse_str::<syn::Ident>(resource)?;
                    // Child resources own their operation names; exporting
                    // their modules with a glob makes
                    // get/list/update ambiguous here.
                    Ok(quote!(pub use self::#name::#resource;))
                } else {
                    Ok(quote!(pub use self::#name::*;))
                }
            })
            .collect::<Result<_, syn::Error>>()
            .map_err(|cause| rrgen::Error::Message(format!("invalid resource export: {cause}")))?;
        let file = syn::parse2(quote! {
            #(pub mod #names;)*
            #(#exports)*
            #resource
        })
        .map_err(|cause| rrgen::Error::Message(format!("invalid module declarations: {cause}")))?;
        generator.generate(
            include_str!("../../templates/modules.rs.tera"),
            &serde_json::json!({
                "module_path": serde_json::to_string(&module_path)?,
                "docs": docs,
                "declarations": super::format_rust(file),
            }),
        )?;
        let old_module = staging_dir.join(&directory).join("mod.rs");
        if old_module.is_file() {
            std::fs::remove_file(old_module)?;
        }
        if resource.is_some() {
            let old_resource = staging_dir.join(&directory).join("resource.rs");
            if old_resource.is_file() {
                std::fs::remove_file(old_resource)?;
            }
        }
        if directory.parent().is_none_or(|parent| parent.as_os_str().is_empty()) {
            let name = directory.file_name().unwrap().to_str().unwrap().to_owned();
            let facade = resource_names.get(&module_path).cloned();
            let doc = match (&facade, name.as_str()) {
                (Some(_), _) => format!("The `{}` resource.", name.replace('_', " ")),
                // `common` genuinely spans resources; other operation-less
                // domains are the data types of their own resource.
                (None, "common") => "Types shared across resources.".into(),
                (None, _) => format!("Data types of the `{}` resource.", name.replace('_', " ")),
            };
            library.insert(name.clone(), LibraryModule { name, doc, facade });
        }
    }
    let mut modules: Vec<LibraryModule> = library.into_values().collect();
    for name in root_files {
        let doc = match name.as_str() {
            "pagination" => "Pagination envelopes and the page limit type.".into(),
            _ => format!("The `{name}` module."),
        };
        modules.push(LibraryModule { name, doc, facade: None });
    }
    modules.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(modules)
}

/// Documentation header for a resource module: names the entry point and
/// indexes the operations with their descriptions.
fn resource_module_docs(directory: &Path, resource: &Resource) -> String {
    let name = directory.file_name().unwrap().to_str().unwrap();
    // The accessor chain mirrors the module path: nested resources hang off
    // their parent's facade, so `customer_portal/benefit_grants` is reached
    // through `client.customer_portal().benefit_grants()`.
    let chain = directory
        .components()
        .map(|part| part.as_os_str().to_str().unwrap())
        .collect::<Vec<_>>()
        .join("().")
        .to_string();
    // Intra-doc links cannot use `crate::` paths: the version pipeline
    // rewrites code paths into the version namespace but leaves doc comments
    // untouched. `super` chains resolve in both the namespaced SDK and the
    // playground's root layout.
    let depth = directory.components().count();
    let client = format!("{}client::PolarClient", "super::".repeat(depth));
    // Namespace resources without operations of their own point at their
    // first child accessor instead of an operation.
    let example = match (resource.methods.first(), resource.accessors.first()) {
        (Some(method), _) => format!("client.{chain}().{}()", method.name),
        (None, Some(accessor)) => format!("client.{chain}().{}()", accessor.name),
        (None, None) => format!("client.{chain}()"),
    };
    let mut docs = format!(
        "//! Operations and data types for the `{name}` resource.\n//!\n//! The entry point is \
         [`{facade}`], reached through the accessors on\n//! [`PolarClient`]({client}), for \
         example\n//! `{example}`.\n",
        facade = resource.name,
    );
    if !resource.methods.is_empty() {
        docs.push_str("//!\n//! # Operations\n//!\n");
        for method in &resource.methods {
            let summary = method
                .description
                .as_deref()
                .and_then(|description| description.lines().next())
                .map(|line| format!(" — {line}"))
                .unwrap_or_default();
            docs.push_str(&format!("//! - [`{}`]({}){summary}\n", method.name, method.name));
        }
    }
    docs
}

/// Documentation header for data-only module directories.
fn data_module_docs(directory: &Path) -> String {
    let name = directory.file_name().unwrap().to_str().unwrap();
    match directory.to_str() {
        Some("common") => "//! Types shared across resources: branded identifiers, shared\n//! \
                           enumerations, and Serde helpers.\n"
            .into(),
        _ if directory.parent().is_none_or(|parent| parent.as_os_str().is_empty()) => format!(
            "//! Data types of the `{name}` resource, grouped under their own\n//! submodules.\n"
        ),
        _ => "//! Submodules of the parent resource.\n".into(),
    }
}

pub fn generate_library(
    staging_dir: &Path,
    version: &str,
    modules: &[LibraryModule],
) -> Result<rrgen::GenResult, rrgen::Error> {
    rrgen::RRgen::with_working_dir(staging_dir).generate(
        include_str!("../../templates/lib.rs.tera"),
        &serde_json::json!({
            "version": version,
            "modules": modules
                .iter()
                .map(|module| serde_json::json!({
                    "name": module.name,
                    "doc": module.doc,
                    "facade": module.facade,
                }))
                .collect::<Vec<_>>(),
        }),
    )
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::templates::{
        client::ResourceAccessor,
        resource::ResourceMethod,
        test_support::{TestResult, assert_generated, assert_source},
    };

    #[test]
    fn library() -> TestResult {
        assert_generated("library", "lib.rs", |output| {
            generate_library(
                output,
                "2026-10",
                &[LibraryModule {
                    name: "organizations".into(),
                    doc: "The `organizations` resource.".into(),
                    facade: Some("Organizations".into()),
                }],
            )
        })
    }

    fn collect_sources(
        directory: &Path,
        root: &Path,
        sources: &mut BTreeMap<String, String>,
    ) -> std::io::Result<()> {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                collect_sources(&entry.path(), root, sources)?;
            } else {
                let path = entry.path();
                let relative =
                    path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                sources.insert(relative, fs::read_to_string(path)?);
            }
        }
        Ok(())
    }

    fn assert_modules(
        name: &str,
        files: &[&str],
        resources: BTreeMap<String, Resource>,
    ) -> TestResult {
        let output = tempfile::tempdir()?;
        let files = files.iter().map(|file| (*file).to_owned()).collect();
        generate_modules(output.path(), &files, resources)?;
        let mut sources = BTreeMap::new();
        collect_sources(output.path(), output.path(), &mut sources)?;
        let source = sources
            .into_iter()
            .map(|(path, source)| format!("// {path}\n{source}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_source(name, &source);
        Ok(())
    }

    #[test]
    fn shared_and_domain_exports() -> TestResult {
        assert_modules(
            "modules_exports",
            &[
                "organizations/types.rs",
                "organizations/enums.rs",
                "organizations/newtypes.rs",
                "common/serde_helpers.rs",
                "common/ids.rs",
                "pagination.rs",
            ],
            BTreeMap::new(),
        )
    }

    #[test]
    fn resource_in_domain_module() -> TestResult {
        assert_modules(
            "modules_resource",
            &["organizations/list.rs", "organizations/types.rs"],
            BTreeMap::from([(
                "organizations.rs".into(),
                Resource {
                    name: "Organizations".into(),
                    accessors: vec![],
                    methods: vec![ResourceMethod {
                        name: "list".into(),
                        description: Some("List organizations.".into()),
                        operation_type: "crate::organizations::ListOrganizations".into(),
                        arguments: vec![],
                        has_params: true,
                        optional_payload: false,
                    }],
                },
            )]),
        )
    }

    #[test]
    fn nested_resources_export_only_resource_names() -> TestResult {
        let customers = Resource { name: "Customers".into(), methods: vec![], accessors: vec![] };
        let subscriptions =
            Resource { name: "Subscriptions".into(), methods: vec![], accessors: vec![] };
        let portal = Resource {
            name: "CustomerPortal".into(),
            methods: vec![],
            accessors: vec![
                ResourceAccessor {
                    name: "customers".into(),
                    rust_type: "crate::customer_portal::customers::Customers".into(),
                    facade: "Customers".into(),
                },
                ResourceAccessor {
                    name: "subscriptions".into(),
                    rust_type: "crate::customer_portal::subscriptions::Subscriptions".into(),
                    facade: "Subscriptions".into(),
                },
            ],
        };
        assert_modules(
            "modules_nested_resources",
            &[
                "customer_portal/customers/get.rs",
                "customer_portal/customers/types.rs",
                "customer_portal/subscriptions/get.rs",
                "customer_portal/subscriptions/types.rs",
                "customer_portal/enums.rs",
            ],
            BTreeMap::from([
                ("customer_portal.rs".into(), portal),
                ("customer_portal/customers.rs".into(), customers),
                ("customer_portal/subscriptions.rs".into(), subscriptions),
            ]),
        )
    }
}
