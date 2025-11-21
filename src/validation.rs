use crate::ir::{FieldType, Schema};
use anyhow::{bail, Result};
use std::collections::HashSet;

/// Basic validation of the parsed schema.
pub fn validate_schema(schema: &Schema) -> Result<()> {
    if schema.service_name.trim().is_empty() {
        bail!("schema.name must not be empty");
    }

    if schema.models.is_empty() {
        bail!("At least one model must be defined under models:");
    }

    // Check model names are unique (Schema already builds index, but we add error text).
    let mut names = HashSet::new();
    for m in &schema.models {
        if !names.insert(m.name.clone()) {
            bail!("Duplicate model name {}", m.name);
        }
    }

    // Validate fields and foreign keys.
    for model in &schema.models {
        let mut field_names = HashSet::new();
        for f in &model.fields {
            if !field_names.insert(f.name.clone()) {
                bail!("Duplicate field {} in model {}", f.name, model.name);
            }

            // Check types are supported (they already are through the enum).
            match f.field_type {
                FieldType::String
                | FieldType::Uuid
                | FieldType::Int
                | FieldType::Bool
                | FieldType::DateTime
                | FieldType::Text => {}
            }

            if let Some(fk) = &f.foreign_key {
                let target_model = schema
                    .find_model(&fk.target_model)
                    .ok_or_else(|| anyhow::anyhow!("Unknown model {} referenced in {}", fk.target_model, model.name))?;

                let target_field = target_model
                    .fields
                    .iter()
                    .find(|tf| tf.name == fk.target_field)
                    .ok_or_else(|| anyhow::anyhow!(
                        "Unknown field {} on model {} referenced from {}.{}",
                        fk.target_field, fk.target_model, model.name, f.name
                    ))?;

                // Simple type check for foreign key compatibility.
                if target_field.field_type != f.field_type {
                    bail!(
                        "Type mismatch for foreign key {}.{} referencing {}.{}",
                        model.name,
                        f.name,
                        fk.target_model,
                        fk.target_field
                    );
                }
            }
        }

        // Require at least one primary key field.
        let pk_count = model.fields.iter().filter(|f| f.is_primary_key).count();
        if pk_count == 0 {
            bail!("Model {} must have a primary key field", model.name);
        } else if pk_count > 1 {
            bail!("Model {} has more than one primary key field", model.name);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Field, FieldType, Model, Schema, ForeignKey};

    fn mk_model(name: &str, table: &str, fields: Vec<Field>) -> Model {
        Model {
            name: name.to_string(),
            table_name: table.to_string(),
            fields,
            relations: Vec::new(),
        }
    }

    fn mk_field(name: &str, ft: FieldType, pk: bool, not_null: bool) -> Field {
        Field {
            name: name.to_string(),
            field_type: ft,
            is_primary_key: pk,
            is_not_null: not_null,
            is_unique: false,
            default: None,
            foreign_key: None,
        }
    }

    #[test]
    fn valid_minimal_schema() {
        let m = mk_model("A", "a", vec![mk_field("id", FieldType::Uuid, true, true)]);
        let schema = Schema::new("SVC".to_string(), vec![m]);
        assert!(validate_schema(&schema).is_ok());
    }

    #[test]
    fn valid_blog_service() {
        let user = mk_model(
            "User",
            "users",
            vec![mk_field("id", FieldType::Uuid, true, true)],
        );
        let mut post_field = mk_field("user_id", FieldType::Uuid, false, false);
        post_field.foreign_key = Some(ForeignKey { target_model: "User".to_string(), target_field: "id".to_string() });
        let post = mk_model(
            "Post",
            "posts",
            vec![mk_field("id", FieldType::Uuid, true, true), post_field],
        );
        let schema = Schema::new("BlogService".to_string(), vec![user, post]);
        assert!(validate_schema(&schema).is_ok());
    }

    #[test]
    fn error_empty_service_name() {
        let m = mk_model("A", "a", vec![mk_field("id", FieldType::Uuid, true, true)]);
        let schema = Schema::new("".to_string(), vec![m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("schema.name must not be empty"));
    }

    #[test]
    fn error_no_models() {
        let schema = Schema::new("SVC".to_string(), vec![]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("At least one model"));
    }

    #[test]
    fn error_duplicate_model_names() {
        let a = mk_model("A", "a", vec![mk_field("id", FieldType::Uuid, true, true)]);
        let b = mk_model("A", "a2", vec![mk_field("id", FieldType::Uuid, true, true)]);
        let schema = Schema::new("SVC".to_string(), vec![a, b]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("Duplicate model name"));
    }

    #[test]
    fn error_duplicate_field_names() {
        let f1 = mk_field("id", FieldType::Uuid, true, true);
        let f2 = mk_field("id", FieldType::Uuid, false, false);
        let m = mk_model("A", "a", vec![f1, f2]);
        let schema = Schema::new("SVC".to_string(), vec![m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("Duplicate field"));
    }

    #[test]
    fn error_no_primary_key() {
        let m = mk_model("A", "a", vec![mk_field("id", FieldType::Uuid, false, false)]);
        let schema = Schema::new("SVC".to_string(), vec![m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("must have a primary key"));
    }

    #[test]
    fn error_multiple_primary_keys() {
        let f1 = mk_field("id", FieldType::Uuid, true, true);
        let f2 = mk_field("id2", FieldType::Uuid, true, true);
        let m = mk_model("A", "a", vec![f1, f2]);
        let schema = Schema::new("SVC".to_string(), vec![m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("more than one primary key"));
    }

    #[test]
    fn error_fk_unknown_model() {
        let mut f = mk_field("other_id", FieldType::Uuid, false, false);
        f.foreign_key = Some(ForeignKey { target_model: "Nope".to_string(), target_field: "id".to_string() });
        let m = mk_model("A", "a", vec![mk_field("id", FieldType::Uuid, true, true), f]);
        let schema = Schema::new("SVC".to_string(), vec![m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("Unknown model"));
    }

    #[test]
    fn error_fk_unknown_field() {
        let user = mk_model("User", "users", vec![mk_field("id", FieldType::Uuid, true, true)]);
        let mut f = mk_field("user_id", FieldType::Uuid, false, false);
        f.foreign_key = Some(ForeignKey { target_model: "User".to_string(), target_field: "nope".to_string() });
        let m = mk_model("Post", "posts", vec![mk_field("id", FieldType::Uuid, true, true), f]);
        let schema = Schema::new("SVC".to_string(), vec![user, m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("Unknown field"));
    }

    #[test]
    fn error_fk_type_mismatch() {
        let user = mk_model("User", "users", vec![mk_field("id", FieldType::Int, true, true)]);
        let mut f = mk_field("user_id", FieldType::Uuid, false, false);
        f.foreign_key = Some(ForeignKey { target_model: "User".to_string(), target_field: "id".to_string() });
        let m = mk_model("Post", "posts", vec![mk_field("id", FieldType::Uuid, true, true), f]);
        let schema = Schema::new("SVC".to_string(), vec![user, m]);
        let res = validate_schema(&schema);
        assert!(res.is_err());
        assert!(res.err().unwrap().to_string().contains("Type mismatch"));
    }
}
