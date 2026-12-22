use config::{Config, File};
use sqlx::{PgPool, Pool, postgres::PgPoolOptions};

use crate::configuration::entity::Settings;

pub fn get_settings() -> Result<Settings, config::ConfigError> {
    let settings = Config::builder()
        .add_source(File::new("configuration.yaml", config::FileFormat::Yaml))
        .build()?;
    settings.try_deserialize::<Settings>()
}

pub async fn get_dbconnection(
    connection_string: String,
) -> Result<Pool<sqlx::Postgres>, sqlx::Error> {
    PgPoolOptions::new().connect(&connection_string).await
}
#[expect(dead_code, reason = "reserved for integration-test database setup")]
pub async fn get_dbconnection_without_name(
    connection_string: String,
) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new().connect(&connection_string).await
}
