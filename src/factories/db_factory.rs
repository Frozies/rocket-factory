use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::Schema;

/// Generates src/db.rs which sets up a Postgres connection pool using sqlx.
pub struct DbModuleFactory;

impl FileFactory for DbModuleFactory {
    fn render(&self, _schema: &Schema) -> Vec<GeneratedFile> {
        let contents = r#"use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::env;

pub type DbPool = PgPool;

/// Initialize a Postgres connection pool using the DATABASE_URL environment variable.
pub async fn init_pool() -> Result<DbPool, sqlx::Error> {
    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL environment variable must be set");

    PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
}
"#;

        vec![GeneratedFile {
            path: "src/db.rs".to_string(),
            contents: contents.to_string(),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Schema, Model, Field, FieldType};

    fn mk_schema() -> Schema {
        let m = Model { name: "A".to_string(), table_name: "a".to_string(), fields: vec![Field { name: "id".to_string(), field_type: FieldType::Uuid, is_primary_key: true, is_not_null: true, is_unique: false, default: None, foreign_key: None }], relations: Vec::new() };
        Schema::new("SVC".to_string(), vec![m])
    }

    #[test]
    fn db_rs_contains_pool_and_init() {
        let schema = mk_schema();
        let f = DbModuleFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "src/db.rs");
        assert!(file.contents.contains("pub type DbPool = PgPool"));
        assert!(file.contents.contains("init_pool"));
        assert!(file.contents.contains("DATABASE_URL"));
    }
}
