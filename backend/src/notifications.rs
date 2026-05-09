use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: Uuid,
    pub kind: String,
    pub message: String,
    pub source: String,
    pub created_at: DateTime<Utc>,
    pub unread: bool,
}

impl NotificationItem {
    pub fn new(kind: &str, message: &str, source: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            kind: kind.to_string(),
            message: message.to_string(),
            source: source.to_string(),
            created_at: Utc::now(),
            unread: true,
        }
    }
}
