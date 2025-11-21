use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::{Field, FieldType, Model, Schema};
use crate::util::{rust_field_name, rust_type_for_field};

/// Generates src/models.rs which contains data structs for each model.
pub struct ModelsFactory;

impl FileFactory for ModelsFactory {
    fn render(&self, schema: &Schema) -> Vec<GeneratedFile> {
        let mut contents = String::new();

        contents.push_str("use serde::{Deserialize, Serialize};\n");
        contents.push_str("use sqlx::FromRow;\n");
        contents.push_str("use uuid::Uuid;\n");
        contents.push_str("use chrono::NaiveDateTime;\n\n");

        for model in &schema.models {
            contents.push_str(&render_model_struct(model));
            contents.push('\n');
        }

        vec![GeneratedFile {
            path: "src/models.rs".to_string(),
            contents,
        }]
    }
}

fn render_model_struct(model: &Model) -> String {
    let mut s = String::new();

    s.push_str("#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]\n");
    s.push_str(&format!("pub struct {} {{\n", model.name));

    for field in &model.fields {
        let rust_name = rust_field_name(&field.name);
        let rust_type = rust_type_for_field(field);
        s.push_str(&format!("    pub {}: {},\n", rust_name, rust_type));
    }

    s.push_str("}\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Schema, Model, Field, FieldType};

    fn mk_model_with_fields() -> Model {
        Model {
            name: "User".to_string(),
            table_name: "users".to_string(),
            fields: vec![
                Field { name: "id".to_string(), field_type: FieldType::Uuid, is_primary_key: true, is_not_null: true, is_unique: false, default: None, foreign_key: None },
                Field { name: "email".to_string(), field_type: FieldType::String, is_primary_key: false, is_not_null: true, is_unique: true, default: None, foreign_key: None },
                Field { name: "created_at".to_string(), field_type: FieldType::DateTime, is_primary_key: false, is_not_null: false, is_unique: false, default: None, foreign_key: None },
            ],
            relations: Vec::new(),
        }
    }

    #[test]
    fn models_rs_contains_structs_and_fields() {
        let m = mk_model_with_fields();
        let schema = Schema::new("SVC".to_string(), vec![m]);
        let f = ModelsFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "src/models.rs");
        assert!(file.contents.contains("pub struct User"));
        assert!(file.contents.contains("pub id: Uuid"));
        assert!(file.contents.contains("pub email: String"));
        assert!(file.contents.contains("pub created_at: Option<NaiveDateTime>"));
        assert!(file.contents.contains("Serialize, Deserialize, FromRow"));
    }
}
