use rocket::Config;
use rocket_factory::api::{generator_routes, health, GeneratorConfig};

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    // Default config
    let config = GeneratorConfig {
        max_body_bytes: 1_000_000,
        max_resources: 100,
    };

    // Ensure Rocket binds to 0.0.0.0 so it's reachable from Docker host/container mappings
    let figment = Config::figment()
        .merge(("address", "0.0.0.0"))
        .merge(("port", 8000));

    let _rocket = rocket::custom(figment)
        .manage(config)
        // mount health at root for container healthchecks
        .mount("/", rocket::routes![health])
        .mount("/generator", generator_routes())
        .launch()
        .await?;

    Ok(())
}
