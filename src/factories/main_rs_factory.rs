use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::Schema;

/// Generates src/main.rs for the generated Rocket API project.
pub struct MainRsFactory;

impl FileFactory for MainRsFactory {
    fn render(&self, _schema: &Schema) -> Vec<GeneratedFile> {
        let contents = r#"#[macro_use]
extern crate rocket;

mod db;
mod models;
mod routes;

use db::DbPool;
use rocket::fairing::AdHoc;

#[launch]
async fn rocket() -> _ {
    let pool_fairing = AdHoc::try_on_ignite("Database Pool", |rocket| async {
        match db::init_pool().await {
            Ok(pool) => Ok(rocket.manage(pool)),
            Err(e) => {
                eprintln!("Failed to create database pool: {e}");
                Err(rocket)
            }
        }
    });

    rocket::build()
        .attach(pool_fairing)
        .mount("/", routes::all_routes())
}
"#;

        vec![GeneratedFile {
            path: "src/main.rs".to_string(),
            contents: contents.to_string(),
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
    fn main_rs_contains_expected_stubs() {
        let schema = Schema::new("BlogService".to_string(), vec![mk_model("User")]);
        let f = MainRsFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "src/main.rs");
        assert!(file.contents.contains("mod db;"));
        assert!(file.contents.contains("mod models;"));
        assert!(file.contents.contains("mod routes;"));
        assert!(file.contents.contains("#[launch]"));
    }
}
