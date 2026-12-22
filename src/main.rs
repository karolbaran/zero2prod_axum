use axum_leptos_zero2prod::application::boundary::{ApplicationError, run};

#[tokio::main]
async fn main() -> Result<(), ApplicationError> {
    run().await
}
