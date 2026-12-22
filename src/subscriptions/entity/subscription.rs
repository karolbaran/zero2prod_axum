use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Subscription {
    pub email: String,
    pub id: Uuid,
    pub name: String,
    pub subscribed_at: DateTime<Utc>,
}
