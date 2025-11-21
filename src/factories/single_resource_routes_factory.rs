use crate::factories::{FileFactory, GeneratedFile};
use crate::ir::{Field, FieldType, Model, Schema};
use crate::util::{module_name_for_model, rust_field_name, rust_type_for_field};

/// Generates src/routes/<resource>.rs for each model with basic CRUD routes.
/// The routes use sqlx and Rocket JSON bodies.
/// The SQL queries are generated based on the model fields.
pub struct SingleResourceRoutesFactory;

impl FileFactory for SingleResourceRoutesFactory {
    fn render(&self, schema: &Schema) -> Vec<GeneratedFile> {
        let mut files = Vec::new();

        for model in &schema.models {
            let module_name = module_name_for_model(&model.name);
            let path = format!("src/routes/{}.rs", module_name);
            let contents = render_routes_module(schema, model);
            files.push(GeneratedFile { path, contents });
        }

        files
    }
}

fn render_routes_module(schema: &Schema, model: &Model) -> String {
    let mut s = String::new();

    s.push_str("use crate::db::DbPool;\n");
    s.push_str("use crate::models::*;\n");
    s.push_str("use rocket::serde::json::Json;\n");
    s.push_str("use rocket::http::Status;\n");
    s.push_str("use rocket::State;\n");
    s.push_str("use rocket::Route;\n");
    s.push_str("use sqlx::Error;\n");
    s.push_str("use uuid::Uuid;\n\n");

    let pk_field = schema
        .primary_key_field(model)
        .expect("Validation ensures primary key exists");

    let pk_rust_type = rust_type_for_pk(pk_field);
    let table_name = &model.table_name;
    let resource_path = format!("/{}", table_name);

    // List route
    s.push_str(&format!(
        "#[get(\"{resource_path}\")]\n"
    ));
    s.push_str(&format!(
        "pub async fn list(pool: &State<DbPool>) -> Result<Json<Vec<{}>>, Status> {{\n",
        model.name
    ));
    s.push_str(&format!(
        "    let result = sqlx::query_as::<_, {}>(\"SELECT {} FROM {}\")\n",
        model.name,
        sql_select_field_list(model),
        table_name
    ));
    s.push_str("        .fetch_all(pool.inner())\n");
    s.push_str("        .await;\n");
    s.push_str("    match result {\n");
    s.push_str("        Ok(records) => Ok(Json(records)),\n");
    s.push_str("        Err(_) => Err(Status::InternalServerError),\n");
    s.push_str("    }\n");
    s.push_str("}\n\n");

    // Get by id
    s.push_str(&format!(
        "#[get(\"{resource_path}/<id>\")]\n"
    ));
    s.push_str(&format!(
        "pub async fn get(pool: &State<DbPool>, id: {pk_rust_type}) -> Result<Json<{}>, Status> {{\n",
        model.name
    ));
    s.push_str(&format!(
        "    let result = sqlx::query_as::<_, {}>(\"SELECT {} FROM {} WHERE {} = $1\")\n",
        model.name,
        sql_select_field_list(model),
        table_name,
        pk_field.name
    ));
    s.push_str("        .bind(id)\n");
    s.push_str("        .fetch_one(pool.inner())\n");
    s.push_str("        .await;\n");
    s.push_str("    match result {\n");
    s.push_str("        Ok(record) => Ok(Json(record)),\n");
    s.push_str("        Err(Error::RowNotFound) => Err(Status::NotFound),\n");
    s.push_str("        Err(_) => Err(Status::InternalServerError),\n");
    s.push_str("    }\n");
    s.push_str("}\n\n");

    // Create route
    s.push_str(&format!(
        "#[post(\"{resource_path}\", data = \"<payload>\")]\n"
    ));
    s.push_str(&format!(
        "pub async fn create(pool: &State<DbPool>, payload: Json<{}>) -> Result<Json<{}>, Status> {{\n",
        model.name, model.name
    ));
    s.push_str("    let item = payload.into_inner();\n");
    s.push_str(&format!(
        "    let result = sqlx::query_as::<_, {}>(\"{}\")\n",
        model.name,
        sql_insert_statement(model)
    ));
    for field in &model.fields {
        let rust_name = rust_field_name(&field.name);
        s.push_str(&format!("        .bind(item.{})\n", rust_name));
    }
    s.push_str("        .fetch_one(pool.inner())\n");
    s.push_str("        .await;\n");
    s.push_str("    match result {\n");
    s.push_str("        Ok(record) => Ok(Json(record)),\n");
    s.push_str("        Err(_) => Err(Status::InternalServerError),\n");
    s.push_str("    }\n");
    s.push_str("}\n\n");

    // Update route
    s.push_str(&format!(
        "#[put(\"{resource_path}/<id>\", data = \"<payload>\")]\n"
    ));
    s.push_str(&format!(
        "pub async fn update(pool: &State<DbPool>, id: {pk_rust_type}, payload: Json<{}>) -> Result<Json<{}>, Status> {{\n",
        model.name, model.name
    ));
    s.push_str("    let item = payload.into_inner();\n");
    s.push_str(&format!(
        "    let result = sqlx::query_as::<_, {}>(\"{}\")\n",
        model.name,
        sql_update_statement(model, pk_field)
    ));
    for field in &model.fields {
        if field.name == pk_field.name {
            continue;
        }
        let rust_name = rust_field_name(&field.name);
        s.push_str(&format!("        .bind(item.{})\n", rust_name));
    }
    s.push_str("        .bind(id)\n");
    s.push_str("        .fetch_one(pool.inner())\n");
    s.push_str("        .await;\n");
    s.push_str("    match result {\n");
    s.push_str("        Ok(record) => Ok(Json(record)),\n");
    s.push_str("        Err(Error::RowNotFound) => Err(Status::NotFound),\n");
    s.push_str("        Err(_) => Err(Status::InternalServerError),\n");
    s.push_str("    }\n");
    s.push_str("}\n\n");

    // Delete route
    s.push_str(&format!(
        "#[delete(\"{resource_path}/<id>\")]\n"
    ));
    s.push_str(&format!(
        "pub async fn delete(pool: &State<DbPool>, id: {pk_rust_type}) -> Result<Status, Status> {{\n"
    ));
    s.push_str(&format!(
        "    let result = sqlx::query(\"DELETE FROM {} WHERE {} = $1\")\n",
        table_name, pk_field.name
    ));
    s.push_str("        .bind(id)\n");
    s.push_str("        .execute(pool.inner())\n");
    s.push_str("        .await;\n");
    s.push_str("    match result {\n");
    s.push_str("        Ok(r) => {\n");
    s.push_str("            if r.rows_affected() == 0 {\n");
    s.push_str("                Err(Status::NotFound)\n");
    s.push_str("            } else {\n");
    s.push_str("                Ok(Status::NoContent)\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        Err(_) => Err(Status::InternalServerError),\n");
    s.push_str("    }\n");
    s.push_str("}\n\n");

    // routes() function
    s.push_str("pub fn routes() -> Vec<Route> {\n");
    s.push_str("    routes![list, get, create, update, delete]\n");
    s.push_str("}\n");

    s
}

fn sql_select_field_list(model: &Model) -> String {
    model
        .fields
        .iter()
        .map(|f| f.name.clone())
        .collect::<Vec<_>>()
        .join(", ")
}

fn sql_insert_statement(model: &Model) -> String {
    let table_name = &model.table_name;
    let column_list = sql_select_field_list(model);
    let placeholders = (1..=model.fields.len())
        .map(|i| format!("${}", i))
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "INSERT INTO {table_name} ({column_list}) VALUES ({placeholders}) RETURNING {column_list}"
    )
}

fn sql_update_statement(model: &Model, pk_field: &Field) -> String {
    let table_name = &model.table_name;

    let mut assignments = Vec::new();
    let mut index = 1;
    for f in &model.fields {
        if f.name == pk_field.name {
            continue;
        }
        assignments.push(format!("{} = ${}", f.name, index));
        index += 1;
    }
    let set_clause = assignments.join(", ");
    let pk_placeholder = format!("${}", index);

    let column_list = sql_select_field_list(model);

    format!(
        "UPDATE {table_name} SET {set_clause} WHERE {} = {pk_placeholder} RETURNING {column_list}",
        pk_field.name
    )
}

fn rust_type_for_pk(field: &Field) -> String {
    match field.field_type {
        FieldType::Uuid => "Uuid".to_string(),
        FieldType::Int => "i32".to_string(),
        FieldType::Bool => "bool".to_string(),
        FieldType::String | FieldType::Text => "String".to_string(),
        FieldType::DateTime => "NaiveDateTime".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Schema, Model, Field, FieldType};

    fn mk_post_model() -> Model {
        Model {
            name: "Post".to_string(),
            table_name: "posts".to_string(),
            fields: vec![
                Field { name: "id".to_string(), field_type: FieldType::Uuid, is_primary_key: true, is_not_null: true, is_unique: false, default: None, foreign_key: None },
                Field { name: "title".to_string(), field_type: FieldType::String, is_primary_key: false, is_not_null: true, is_unique: false, default: None, foreign_key: None },
                Field { name: "body".to_string(), field_type: FieldType::Text, is_primary_key: false, is_not_null: false, is_unique: false, default: None, foreign_key: None },
            ],
            relations: Vec::new(),
        }
    }

    #[test]
    fn single_resource_routes_generate_crud_and_sql() {
        let m = mk_post_model();
        let schema = Schema::new("SVC".to_string(), vec![m.clone()]);
        let f = SingleResourceRoutesFactory;
        let files = f.render(&schema);
        assert_eq!(files.len(), 1);
        let file = &files[0];
        assert_eq!(file.path, "src/routes/post.rs");
        let c = &file.contents;

        // Check route handlers
        assert!(c.contains("pub async fn list"));
        assert!(c.contains("pub async fn get"));
        assert!(c.contains("pub async fn create"));
        assert!(c.contains("pub async fn update"));
        assert!(c.contains("pub async fn delete"));

        // Check route macros
        assert!(c.contains("#[get(\"/posts\")]") || c.contains("# [get("));
        assert!(c.contains("#[get(\"/posts/<id>\")]") || c.contains("get(\"/posts/<id>\")"));

        // SQL snippets
        assert!(c.contains("SELECT id, title, body FROM posts"));
        assert!(c.contains("INSERT INTO posts (id, title, body) VALUES ("));
        assert!(c.contains("UPDATE posts SET title = $1, body = $2 WHERE id = $3 RETURNING id, title, body"));
        assert!(c.contains("DELETE FROM posts WHERE id = $1"));

        // routes macro
        assert!(c.contains("routes![list, get, create, update, delete]") || c.contains("routes!"));
    }
}
