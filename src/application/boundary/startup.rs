use std::{error::Error, fmt};

use axum::{
    Router,
    routing::{get, post},
};
use sqlx::PgPool;
use tokio::net::TcpListener;

use crate::{
    configuration::control::{get_dbconnection, get_settings},
    health::boundary::{db_probe, http_probe},
    subscriptions::boundary::{subscribe, subscriptions, subscriptions_form_data},
};

#[derive(Debug)]
pub enum ApplicationError {
    Configuration(config::ConfigError),
    Database(sqlx::Error),
    Io(std::io::Error),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuration(error) => write!(f, "failed to read configuration: {error}"),
            Self::Database(error) => write!(f, "failed to connect to database: {error}"),
            Self::Io(error) => write!(f, "failed to bind or serve HTTP: {error}"),
        }
    }
}

impl Error for ApplicationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Configuration(error) => Some(error),
            Self::Database(error) => Some(error),
            Self::Io(error) => Some(error),
        }
    }
}

pub async fn run() -> Result<(), ApplicationError> {
    let settings = get_settings().map_err(ApplicationError::Configuration)?;
    let listener = TcpListener::bind(settings.application.connection_setting())
        .await
        .map_err(ApplicationError::Io)?;
    let pool = get_dbconnection(settings.database.conncetion_setting())
        .await
        .map_err(ApplicationError::Database)?;
    serve(listener, pool).await
}

pub async fn serve(listener: TcpListener, pool: PgPool) -> Result<(), ApplicationError> {
    let app = Router::new()
        .route("/health/http", get(http_probe))
        .route("/health/db", get(db_probe))
        .route("/subscriptions", post(subscribe).get(subscriptions))
        .route("/sub", get(subscriptions_form_data))
        .with_state(pool);

    axum::serve(listener, app)
        .await
        .map_err(ApplicationError::Io)
}
