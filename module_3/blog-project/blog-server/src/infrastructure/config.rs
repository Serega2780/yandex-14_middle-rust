use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    // pub host: String,
    // pub port: u16,
    pub database_url: String,
    // pub jwt_secret: String,
    // #[serde(default)]
    // pub cors_origins: Vec<String>,
    // pub exchange_api_url: String,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| anyhow::anyhow!("DATABASE_URL must be set"))?;

        Ok(Self { database_url })
    }
}
