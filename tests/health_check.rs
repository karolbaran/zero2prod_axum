use std::collections::HashMap;

use axum_leptos_zero2prod::{
    application::boundary::serve, configuration::control::get_settings,
    configuration::entity::Settings, subscriptions::boundary::FormData,
};
use reqwest::{Client, StatusCode};
use sqlx::{AssertSqlSafe, Connection, Executor, PgConnection, PgPool};
use tokio::net::TcpListener;
use uuid::Uuid;

#[derive(Debug)]
pub struct TestApp {
    pub address: String,
    db_pool: PgPool,
}

async fn spawn_app() -> TestApp {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let address = format!("http://127.0.0.1:{}", port);
    let mut configuration = get_settings().expect("Failed to read configuration");
    configuration.database.database_name = Uuid::new_v4().to_string();
    let pool = configure_database(&configuration).await;
    let server = serve(listener, pool.clone());
    tokio::spawn(async move { server.await.expect("Failed to spawn server") });

    TestApp {
        address,
        db_pool: pool,
    }
}

pub async fn configure_database(config: &Settings) -> PgPool {
    let mut connection = PgConnection::connect(&config.database.conncetion_setting_without_db())
        .await
        .expect("Failed to connect to Postgres");
    connection
        .execute(AssertSqlSafe(format!(
            r#"CREATE DATABASE "{}";"#,
            config.database.database_name
        )))
        .await
        .expect("Failed to create database.");

    let connection_pool = PgPool::connect(&config.database.conncetion_setting())
        .await
        .expect("Failed to connect to Postgres.");

    sqlx::migrate!("./migrations")
        .run(&connection_pool)
        .await
        .expect("Failed to migrate the database");

    connection_pool
}

#[tokio::test]
async fn subscribe_return_201_for_a_valid_data() {
    let app = spawn_app().await;
    let client = Client::new();
    let form = FormData {
        name: "karol".to_string(),
        email: "karol@test.com".to_string(),
    };

    let response = client
        .post(format!("{}/subscriptions", app.address))
        .json(&form)
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(StatusCode::CREATED, response.status());

    let saved = sqlx::query!("SELECT email, name FROM subscriptions")
        .fetch_one(&app.db_pool)
        .await
        .expect("Failed to fetch saved subscription.");
    assert_eq!(saved.name, form.name);
    assert_eq!(saved.email, form.email);
}

#[tokio::test]
async fn subscribe_return_400_when_data_is_missing() {
    let app = spawn_app().await;
    let client = Client::new();

    let form = FormData {
        name: "karol".to_string(),
        email: "karol@test.com".to_string(),
    };

    let mut invalid_forms = HashMap::new();
    let mut one = form.clone();
    let mut two = form.clone();
    let mut three = form.clone();
    one.email = "".to_owned();
    two.name = "".to_owned();
    three.email = "".to_owned();
    three.name = "".to_owned();
    invalid_forms.insert("missing the email", one);
    invalid_forms.insert("missing the name", two);
    invalid_forms.insert("missing both name and email", three);

    for (error_message, invalid_form) in invalid_forms {
        let response = client
            .post(format!("{}/subscriptions", app.address))
            .json(&invalid_form)
            .send()
            .await
            .expect("Failed to send request");

        assert_eq!(
            StatusCode::BAD_REQUEST,
            response.status(),
            "The API did not faile with 400 Bad Request when the payload was {}",
            error_message
        )
    }
}

#[tokio::test]
async fn health_check_works() {
    let address = spawn_app().await;
    let client = Client::new();
    let response = client
        .get(format!("{}/health/http", address.address))
        .send()
        .await
        .expect("Failed to bind");

    assert!(response.status().is_success());
    assert_eq!(response.status(), StatusCode::OK);
}
