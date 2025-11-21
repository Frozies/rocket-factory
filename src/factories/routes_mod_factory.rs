use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::Schema;
use crate::util::module_name_for_model;

/// Generates src/routes/mod.rs which wires up all resource modules and routes.
pub struct RoutesModFactory;

impl FileFactory for RoutesModFactory {
    fn render(&self, schema: &Schema) -> Vec<GeneratedFile> {
        let mut contents = String::new();

        contents.push_str("use rocket::Route;\n\n");

        // Declare modules.
        for model in &schema.models {
            let module_name = module_name_for_model(&model.name);
            contents.push_str(&format!("pub mod {};\n", module_name));
        }
        contents.push('\n');

        contents.push_str("pub fn all_routes() -> Vec<Route> {\n");
        contents.push_str("    let mut routes = Vec::new();\n");

        for model in &schema.models {
            let module_name = module_name_for_model(&model.name);
            contents.push_str(&format!(
                "    routes.extend({}::routes());\n",
                module_name
            ));
        }

        contents.push_str("    routes\n");
        contents.push_str("}\n");

        vec![GeneratedFile {
            path: "src/routes/mod.rs".to_string(),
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
    fn routes_mod_contains_modules_and_all_routes() {
        let m1 = mk_model("User");
        let m2 = mk_model("Post");
        let schema = Schema::new("SVC".to_string(), vec![m1, m2]);
        let f = RoutesModFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "src/routes/mod.rs");
        assert!(file.contents.contains("pub mod user;"));
        assert!(file.contents.contains("pub mod post;"));
        assert!(file.contents.contains("pub fn all_routes() -> Vec<Route>"));
        assert!(file.contents.contains("routes.extend(user::routes())")
            || file.contents.contains("routes.extend(user::routes())"));
    }
}
