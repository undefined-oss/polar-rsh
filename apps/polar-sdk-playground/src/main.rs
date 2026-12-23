use std::{error::Error, fs, path::Path};

// The modules below are a checked-in sample of generated SDK output. They are
// compiled to keep validating the shape of generated code, but the binary only
// runs the generator, so most sample items are never used.
#[allow(dead_code, unused_imports)]
mod client;
#[allow(dead_code, unused_imports)]
mod error;
mod generator;
#[allow(dead_code, unused_imports)]
mod models;
mod openapi;
#[allow(dead_code, unused_imports)]
mod query;
mod templates;

fn main() -> Result<(), Box<dyn Error>> {
    let project_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = fs::read_to_string(project_dir.join("src/2026-10.openapi.json"))?;
    generator::generate(&source, &project_dir.join("generated"))
}
