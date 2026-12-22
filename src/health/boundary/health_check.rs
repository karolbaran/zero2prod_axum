use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use sqlx::PgPool;

pub async fn http_probe() -> impl IntoResponse {
    dbg!("http health check");
    StatusCode::OK
}

pub async fn db_probe(State(pool): State<PgPool>) -> impl IntoResponse {
    let result = sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await;
    match result {
        Ok(1) => (StatusCode::OK, "db health check ok".to_owned()),
        Ok(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "db health check failed".to_owned(),
        ),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}
