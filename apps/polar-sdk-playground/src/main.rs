use std::{error::Error, fs, path::Path};

// The modules below are a checked-in sample of generated SDK output. They are
// compiled to keep validating the shape of generated code, but the binary only
// runs the generator, so most sample items are never used. The sample mirrors
// the flat resource layout: one module per resource at the crate root.
#[allow(dead_code, unused_imports)]
mod client;
#[allow(dead_code, unused_imports)]
mod common;
#[allow(dead_code, unused_imports)]
mod error;
mod generator;
mod openapi;
#[allow(dead_code, unused_imports)]
mod organization;
#[allow(dead_code, unused_imports)]
mod pagination;
#[allow(dead_code, unused_imports)]
mod query;
mod templates;

fn main() -> Result<(), Box<dyn Error>> {
    let project_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = fs::read_to_string(project_dir.join("src/2026-10.openapi.json"))?;
    generator::generate(&source, &project_dir.join("generated"))
}
