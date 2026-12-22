use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Json, extract::State};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::subscriptions::entity::Subscription;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct FormData {
    pub name: String,
    pub email: String,
}

pub async fn subscribe(
    State(connection): State<PgPool>,
    Json(data): Json<FormData>,
) -> impl IntoResponse {
    dbg!(&data);
    if data.name.is_empty() && data.email.is_empty() {
        return (StatusCode::BAD_REQUEST, "Name and email is required");
    } else if data.name.is_empty() {
        return (StatusCode::BAD_REQUEST, "Name is required");
    } else if data.email.is_empty() {
        return (StatusCode::BAD_REQUEST, "Email is required");
    };
    let result = sqlx::query!(
        r#"INSERT INTO subscriptions (id,email,name,subscribed_at)
           VALUES ($1,$2,$3,$4)"#,
        Uuid::new_v4(),
        data.email,
        data.name,
        Utc::now()
    )
    .execute(&connection)
    .await;
    match result {
        Ok(res) => {
            dbg!(res);
            (StatusCode::CREATED, "success")
        }
        Err(e) => {
            dbg!(e);
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to insert data")
        }
    }
}

pub async fn subscriptions_form_data(State(connection): State<PgPool>) -> impl IntoResponse {
    sqlx::query!("SELECT * FROM subscriptions")
        .fetch_all(&connection)
        .await
        .map(|rows| {
            let subscriptions: Vec<FormData> = rows
                .into_iter()
                .map(|row| FormData {
                    name: row.name,
                    email: row.email,
                })
                .collect();
            Json(subscriptions)
        })
        .map_err(|e| {
            dbg!(e);
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch data")
        })
}

pub async fn subscriptions(State(conn): State<PgPool>) -> impl IntoResponse {
    sqlx::query_as::<_, Subscription>(r#"SELECT * FROM subscriptions ORDER BY subscribed_at DESC"#)
        .fetch_all(&conn)
        .await
        .map(Json)
        .map_err(|e| {
            dbg!(e);
            (StatusCode::INTERNAL_SERVER_ERROR, "failed to fetch data")
        })
}
