use crate::ir::{
    Field, FieldType, ForeignKey, Model, Relation, RelationType, Schema,
};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Raw schema as it appears in YAML.
#[derive(Debug, Deserialize)]
struct RawRoot {
    schema: RawSchemaMeta,
    models: HashMap<String, RawModel>,
}

#[derive(Debug, Deserialize)]
struct RawSchemaMeta {
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawModel {
    table: String,
    fields: HashMap<String, String>,
}

/// Parse a schema YAML file into the internal representation.
pub fn parse_schema_file(path: &Path) -> Result<Schema> {
    let contents = fs::read_to_string(path)
        .with_context(|| format!("Failed to read schema file {}", path.display()))?;
    parse_schema_str(&contents)
}

/// Parse a YAML string into Schema.
pub fn parse_schema_str(contents: &str) -> Result<Schema> {
    let raw: RawRoot = serde_yaml::from_str(contents)
        .with_context(|| format!("Failed to parse YAML"))?;

    let mut models = Vec::new();
    for (model_name, raw_model) in raw.models {
        let mut fields = Vec::new();
        for (field_name, field_spec) in raw_model.fields {
            let field = parse_field(&field_name, &field_spec)
                .with_context(|| format!("In model {} field {}", model_name, field_name))?;
            fields.push(field);
        }

        let model = Model {
            name: model_name.clone(),
            table_name: raw_model.table,
            fields,
            relations: Vec::new(), // will fill later
        };

        models.push(model);
    }

    // Build schema and then infer relations from foreign keys.
    let mut schema = Schema::new(raw.schema.name, models);
    infer_relations(&mut schema);

    Ok(schema)
}

fn parse_field(name: &str, spec: &str) -> Result<Field> {
    let tokens: Vec<&str> = spec.split_whitespace().collect();
    if tokens.is_empty() {
        bail!("Empty field spec for {}", name);
    }

    let type_token = tokens[0];
    let mut is_primary_key = false;
    let mut is_not_null = false;
    let mut is_unique = false;
    let mut default: Option<String> = None;
    let mut foreign_key: Option<ForeignKey> = None;

    let field_type = parse_field_type(type_token)
        .with_context(|| format!("Unknown type token {}", type_token))?;

    let mut idx = 1;
    while idx < tokens.len() {
        match tokens[idx].to_lowercase().as_str() {
            "primary" => {
                if tokens.get(idx + 1).map(|s| s.to_lowercase()) == Some("key".to_string()) {
                    is_primary_key = true;
                    is_not_null = true;
                    idx += 2;
                    continue;
                }
            }
            "not_null" => {
                is_not_null = true;
            }
            "unique" => {
                is_unique = true;
            }
            "default" => {
                if let Some(val) = tokens.get(idx + 1) {
                    default = Some((*val).to_string());
                    idx += 2;
                    continue;
                } else {
                    bail!("default keyword must be followed by a value");
                }
            }
            "references" => {
                if let Some(target) = tokens.get(idx + 1) {
                    let parts: Vec<&str> = target.split('.').collect();
                    if parts.len() != 2 {
                        bail!("references must be of the form Model.field");
                    }
                    foreign_key = Some(ForeignKey {
                        target_model: parts[0].to_string(),
                        target_field: parts[1].to_string(),
                    });
                    idx += 2;
                    continue;
                } else {
                    bail!("references keyword must be followed by target");
                }
            }
            _ => {
                // Ignore unknown tokens for now to allow future extensions.
            }
        }
        idx += 1;
    }

    Ok(Field {
        name: name.to_string(),
        field_type,
        is_primary_key,
        is_not_null,
        is_unique,
        default,
        foreign_key,
    })
}

fn parse_field_type(token: &str) -> Result<FieldType> {
    match token.to_lowercase().as_str() {
        "string" => Ok(FieldType::String),
        "uuid" => Ok(FieldType::Uuid),
        "int" | "integer" => Ok(FieldType::Int),
        "bool" | "boolean" => Ok(FieldType::Bool),
        "datetime" => Ok(FieldType::DateTime),
        "text" => Ok(FieldType::Text),
        other => Err(anyhow::anyhow!("Unknown field type {}", other)),
    }
}

fn infer_relations(schema: &mut Schema) {
    // For each model and each field with a foreign key, create ManyToOne on source and
    // matching OneToMany on target.
    let models_clone = schema.models.clone();
    let mut relations_by_model: HashMap<String, Vec<Relation>> = HashMap::new();

    for model in &models_clone {
        for field in &model.fields {
            if let Some(fk) = &field.foreign_key {
                let many_to_one = Relation {
                    relation_type: RelationType::ManyToOne,
                    source_model: model.name.clone(),
                    target_model: fk.target_model.clone(),
                    source_field: field.name.clone(),
                    target_field: fk.target_field.clone(),
                };
                relations_by_model
                    .entry(model.name.clone())
                    .or_default()
                    .push(many_to_one.clone());

                let one_to_many = Relation {
                    relation_type: RelationType::OneToMany,
                    source_model: fk.target_model.clone(),
                    target_model: model.name.clone(),
                    source_field: fk.target_field.clone(),
                    target_field: field.name.clone(),
                };
                relations_by_model
                    .entry(fk.target_model.clone())
                    .or_default()
                    .push(one_to_many);
            }
        }
    }

    for model in &mut schema.models {
        if let Some(rels) = relations_by_model.remove(&model.name) {
            model.relations = rels;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{FieldType, RelationType};
    use std::fs;
    use std::path::PathBuf;

    fn write_tmp(yaml: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        p.push(format!("schema_test_{}.yaml", uniq));
        fs::write(&p, yaml).expect("write tmp schema");
        p
    }

    #[test]
    fn parse_simple_model() {
        let yaml = r#"
schema:
  name: TestService
models:
  Foo:
    table: foos
    fields:
      id: uuid primary key
"#;
        let path = write_tmp(yaml);
        let schema = parse_schema_file(&path).expect("parse ok");
        assert_eq!(schema.service_name, "TestService");
        assert_eq!(schema.models.len(), 1);
        let m = &schema.models[0];
        assert_eq!(m.name, "Foo");
        assert_eq!(m.table_name, "foos");
        assert_eq!(m.fields.len(), 1);
        let f = &m.fields[0];
        assert_eq!(f.name, "id");
        assert_eq!(f.field_type, FieldType::Uuid);
        assert!(f.is_primary_key);
        assert!(f.is_not_null);
    }

    #[test]
    fn parse_blog_service_and_relations() {
        let yaml = r#"
schema:
  name: BlogService
models:
  User:
    table: users
    fields:
      id: uuid primary key
      email: string not_null unique
      created_at: datetime

  Post:
    table: posts
    fields:
      id: uuid primary key
      user_id: uuid references User.id
      title: string not_null
      body: text
      created_at: datetime
"#;
        let path = write_tmp(yaml);
        let schema = parse_schema_file(&path).expect("parse ok");
        assert_eq!(schema.service_name, "BlogService");
        // Models present
        assert!(schema.find_model("User").is_some());
        assert!(schema.find_model("Post").is_some());

        let post = schema.find_model("Post").unwrap();
        let user = schema.find_model("User").unwrap();

        // Check foreign key on post.user_id
        let fk_field = post.fields.iter().find(|f| f.name == "user_id").expect("user_id field");
        assert!(fk_field.foreign_key.is_some());
        let fk = fk_field.foreign_key.as_ref().unwrap();
        assert_eq!(fk.target_model, "User");
        assert_eq!(fk.target_field, "id");

        // Relation inference: Post should have ManyToOne to User
        let post_rel = post.relations.iter().find(|r| r.source_model == "Post" && r.target_model == "User").expect("post->user relation");
        assert_eq!(post_rel.relation_type, RelationType::ManyToOne);
        assert_eq!(post_rel.source_field, "user_id");
        assert_eq!(post_rel.target_field, "id");

        // User should have OneToMany to Post
        let user_rel = user.relations.iter().find(|r| r.source_model == "User" && r.target_model == "Post").expect("user->post relation");
        assert_eq!(user_rel.relation_type, RelationType::OneToMany);
        assert_eq!(user_rel.source_field, "id");
        assert_eq!(user_rel.target_field, "user_id");
    }

    #[test]
    fn parse_field_types_and_flags() {
        let yaml = r#"
schema:
  name: TypesService
models:
  T:
    table: t
    fields:
      s: string not_null
      u: uuid
      i: int
      b: bool
      dt: datetime
      txt: text default hello
"#;
        let path = write_tmp(yaml);
        let schema = parse_schema_file(&path).expect("parse ok");
        let m = schema.find_model("T").unwrap();
        let f_s = m.fields.iter().find(|f| f.name == "s").unwrap();
        assert_eq!(f_s.field_type, FieldType::String);
        assert!(f_s.is_not_null);

        let f_u = m.fields.iter().find(|f| f.name == "u").unwrap();
        assert_eq!(f_u.field_type, FieldType::Uuid);

        let f_i = m.fields.iter().find(|f| f.name == "i").unwrap();
        assert_eq!(f_i.field_type, FieldType::Int);

        let f_b = m.fields.iter().find(|f| f.name == "b").unwrap();
        assert_eq!(f_b.field_type, FieldType::Bool);

        let f_dt = m.fields.iter().find(|f| f.name == "dt").unwrap();
        assert_eq!(f_dt.field_type, FieldType::DateTime);

        let f_txt = m.fields.iter().find(|f| f.name == "txt").unwrap();
        assert_eq!(f_txt.field_type, FieldType::Text);
        assert_eq!(f_txt.default.as_deref(), Some("hello"));
    }

    #[test]
    fn parse_unknown_type_errors() {
        let yaml = r#"
schema:
  name: BadType
models:
  A:
    table: a
    fields:
      x: unknown
"#;
        let path = write_tmp(yaml);
        let res = parse_schema_file(&path);
        assert!(res.is_err());
        let err = res.err().unwrap().to_string();
        assert!(!err.is_empty(), "error should contain a message");
    }

    #[test]
    fn parse_malformed_references_errors() {
        let yaml = r#"
schema:
  name: BadRefs
models:
  A:
    table: a
    fields:
      b_id: uuid references B
"#;
        let path = write_tmp(yaml);
        let res = parse_schema_file(&path);
        assert!(res.is_err());
        let err = res.err().unwrap().to_string();
        assert!(!err.is_empty(), "error should contain a message");
    }

    #[test]
    fn parse_empty_field_spec_errors() {
        let yaml = r#"
schema:
  name: BadEmpty
models:
  A:
    table: a
    fields:
      x: ""
"#;
        let path = write_tmp(yaml);
        let res = parse_schema_file(&path);
        assert!(res.is_err());
        let err = res.err().unwrap().to_string();
        assert!(!err.is_empty(), "error should contain a message");
    }
}
