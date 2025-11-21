use rocket::data::ByteUnit;
use rocket::response::Responder;
use rocket::{post, routes, State, Route, serde::json::Json, get};
use rocket::http::Status;
use serde::Deserialize;
use anyhow::Context;
use std::io::{Cursor, Write};
use tempfile::tempdir;
use zip::write::FileOptions;
use walkdir::WalkDir;
use rocket::tokio::io::AsyncReadExt;

use crate::schema_parser;
use crate::validation::validate_schema;
use crate::generate_project;
use crate::ir::Schema;

#[derive(Clone)]
pub struct GeneratorConfig {
    pub max_body_bytes: usize,
    pub max_resources: usize,
}

#[derive(Deserialize)]
struct GenerateRequest {
    schema_yaml: String,
}

#[derive(serde::Serialize)]
struct ErrorResponse {
    error: String,
}

pub struct ZipResponse {
    pub bytes: Vec<u8>,
}

impl<'r> Responder<'r, 'static> for ZipResponse {
    fn respond_to(self, _req: &'r rocket::Request<'_>) -> rocket::response::Result<'static> {
        let mut build = rocket::Response::build();
        build.header(rocket::http::ContentType::new("application", "zip"));
        build.raw_header("Content-Disposition", "attachment; filename=\"generated.zip\"");
        build.sized_body(self.bytes.len(), Cursor::new(self.bytes));
        Ok(build.finalize())
    }
}

#[post("/", data = "<body>")]
async fn generate<'r>(
    body: rocket::data::Data<'r>,
    config: &State<GeneratorConfig>,
) -> Result<ZipResponse, (rocket::http::Status, Json<ErrorResponse>)> {
    // Read body up to max_body_bytes
    let limit: ByteUnit = (config.max_body_bytes as u64).into();
    let mut buf = Vec::new();
    let mut stream = body.open(limit);
    use rocket::tokio::io::AsyncReadExt as _;
    match stream.read_to_end(&mut buf).await {
        Ok(n) => {
            if n as usize >= config.max_body_bytes {
                return Err((
                    Status::PayloadTooLarge,
                    Json(ErrorResponse { error: format!("Request body too large (max {} bytes)", config.max_body_bytes) }),
                ));
            }
        }
        Err(e) => {
            return Err((Status::InternalServerError, Json(ErrorResponse { error: format!("Failed to read request body: {}", e) })));
        }
    }

    // Parse JSON to extract schema_yaml
    let req: GenerateRequest = match serde_json::from_slice(&buf) {
        Ok(r) => r,
        Err(e) => {
            return Err((Status::BadRequest, Json(ErrorResponse { error: format!("Invalid JSON: {}", e) })));
        }
    };

    // Enforce simple resource count by counting 'models:' occurrences or number of model keys in YAML
    let model_count = match serde_yaml::from_str::<serde_yaml::Value>(&req.schema_yaml) {
        Ok(v) => {
            if let Some(models) = v.get("models") {
                match models {
                    serde_yaml::Value::Mapping(m) => m.len(),
                    _ => 0,
                }
            } else {
                0
            }
        }
        Err(_) => 0,
    };

    if model_count > config.max_resources {
        return Err((
            Status::BadRequest,
            Json(ErrorResponse { error: format!("Too many resources: {} (max {})", model_count, config.max_resources) }),
        ));
    }

    // Parse YAML into Schema
    let schema: Schema = match schema_parser::parse_schema_str(&req.schema_yaml) {
        Ok(s) => s,
        Err(e) => {
            return Err((Status::BadRequest, Json(ErrorResponse { error: format!("Schema parse error: {}", e) })));
        }
    };

    // Validate
    if let Err(e) = validate_schema(&schema) {
        return Err((Status::BadRequest, Json(ErrorResponse { error: format!("Schema validation error: {}", e) })));
    }

    // Generate into tempdir
    let td = match tempdir() {
        Ok(d) => d,
        Err(e) => return Err((Status::InternalServerError, Json(ErrorResponse { error: format!("Failed to create tempdir: {}", e) }))),
    };

    let out_path = td.path();
    if let Err(e) = generate_project(&schema, out_path) {
        return Err((Status::InternalServerError, Json(ErrorResponse { error: format!("Generation failed: {}", e) })));
    }

    // Zip files into in-memory buffer
    let buffer = Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(buffer);
    let options = FileOptions::default().compression_method(zip::CompressionMethod::Stored);

    // Walk generated directory and add files
    for entry in WalkDir::new(out_path) {
        let entry = match entry {
            Ok(e) => e,
            Err(_e) => continue,
        };
        let path = entry.path();
        if path.is_file() {
            let rel = path.strip_prefix(out_path).unwrap();
            let name = rel.to_string_lossy();
            let mut f = match std::fs::File::open(path) {
                Ok(f) => f,
                Err(e) => return Err((Status::InternalServerError, Json(ErrorResponse { error: format!("Failed to open generated file: {}", e) }))),
            };
            let mut contents = Vec::new();
            use std::io::Read;
            if let Err(e) = f.read_to_end(&mut contents) {
                return Err((Status::InternalServerError, Json(ErrorResponse { error: format!("Failed to read generated file: {}", e) })));
            }
            zip.start_file(name.as_ref(), options).map_err(|e| (Status::InternalServerError, Json(ErrorResponse { error: format!("ZIP error: {}", e) })))?;
            zip.write_all(&contents).map_err(|e| (Status::InternalServerError, Json(ErrorResponse { error: format!("ZIP error: {}", e) })))?;
        }
    }

    let writer = zip.finish().map_err(|e| (Status::InternalServerError, Json(ErrorResponse { error: format!("Failed to finish ZIP: {}", e) })))?;

    let bytes = writer.into_inner();

    Ok(ZipResponse { bytes })
}

/// Simple health endpoint for readiness checks. Mounted by binaries at '/'.
#[get("/health")]
pub fn health() -> &'static str {
    "ok"
}

/// Info index at the generator mount root.
#[get("/")]
pub fn index() -> &'static str {
    "Generator API: POST a JSON body { \"schema_yaml\": \"<yaml>\" } to receive a ZIP of the generated project."
}

/// Return the routes for mounting into a Rocket instance (generator mount).
pub fn generator_routes() -> Vec<Route> {
    routes![index, generate]
}
