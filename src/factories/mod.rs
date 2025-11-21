pub mod cargo_toml_factory;
pub mod main_rs_factory;
pub mod db_factory;
pub mod routes_mod_factory;
pub mod single_resource_routes_factory;
pub mod model_factory;

use crate::ir::Schema;

/// A generated file to be written to disk.
#[derive(Debug, Clone)]
pub struct GeneratedFile {
    pub path: String,
    pub contents: String,
}

/// Factory trait to generate one or more files from a schema.
pub trait FileFactory {
    fn render(&self, schema: &Schema) -> Vec<GeneratedFile>;
}
