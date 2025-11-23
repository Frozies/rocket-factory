use rocket::fairing::AdHoc;
use tracing_subscriber::{fmt, EnvFilter};

#[rocket::main]
async fn main() -> anyhow::Result<()> {
    // simple tracing init
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = rocket_factory::api::GeneratorConfig { max_body_bytes: 1_000_000, max_resources: 100 };
    let rocket = rocket::build()
        .manage(config)
        .mount("/generator", rocket_factory::api::generator_routes())
        .attach(AdHoc::on_liftoff("liftoff", |_| Box::pin(async move { tracing::info!("rocket-factory service started"); })));

    rocket.launch().await?;
    Ok(())
}
