use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::Schema;

/// Generates Cargo.toml for the generated Rocket API project.
pub struct CargoTomlFactory;

impl FileFactory for CargoTomlFactory {
    fn render(&self, schema: &Schema) -> Vec<GeneratedFile> {
        let package_name = schema
            .service_name
            .to_lowercase()
            .replace(' ', "_");

        let contents = format!(
            r#"[package]
name = "{package_name}"
version = "0.1.0"
edition = "2021"

[dependencies]
rocket = {{ version = "0.5.0", features = ["json"] }}
serde = {{ version = "1", features = ["derive"] }}
serde_json = "1"
sqlx = {{ version = "0.7", features = ["runtime-tokio-rustls", "postgres", "macros"] }}
uuid = {{ version = "1", features = ["serde", "v4"] }}
chrono = {{ version = "0.4", features = ["serde"] }}
tokio = {{ version = "1", features = ["macros", "rt-multi-thread"] }}
"#,
        );

        vec![GeneratedFile {
            path: "Cargo.toml".to_string(),
            contents,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Field, FieldType, Model, Schema};

    fn mk_model(name: &str) -> Model {
        Model {
            name: name.to_string(),
            table_name: format!("{}s", name.to_lowercase()),
            fields: vec![Field {
                name: "id".to_string(),
                field_type: FieldType::Uuid,
                is_primary_key: true,
                is_not_null: true,
                is_unique: false,
                default: None,
                foreign_key: None,
            }],
            relations: Vec::new(),
        }
    }

    #[test]
    fn cargo_toml_contains_expected() {
        let schema = Schema::new("BlogService".to_string(), vec![mk_model("User")]);
        let f = CargoTomlFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "Cargo.toml");
        assert!(file.contents.contains("rocket"));
        assert!(file.contents.contains("serde"));
        assert!(file.contents.contains("sqlx"));
        assert!(file.contents.contains("uuid"));
        assert!(file.contents.contains("chrono"));
    }
}
