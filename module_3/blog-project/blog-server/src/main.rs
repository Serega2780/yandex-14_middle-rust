use crate::infrastructure::config::AppConfig;
use crate::infrastructure::database::{create_pool, run_migrations};
use crate::infrastructure::logging::init_logging;

mod application;
mod data;
mod domain;
mod infrastructure;
mod presentation;

pub mod blog {
    tonic::include_proto!("blog");
}

// #[actix_web::main]
#[tokio::main]
async fn main() {
    init_logging();

    let config = AppConfig::from_env().expect("invalid configuration");
    let pool = create_pool(&config.database_url)
        .await
        .expect("failed to connect to database");
    run_migrations(&pool)
        .await
        .expect("failed to run migrations");
}
