use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Role {
    Admin,
    Analyst,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TouchpointChannel {
    Website,
    MobileApp,
    Email,
    PhoneSupport,
    InStore,
    SocialMedia,
    DirectMail,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventType {
    PageView,
    Purchase,
    Complaint,
    Inquiry,
    Signup,
    Abandonment,
    Impression,
    Click,
    DwellTime,
    Favorite,
    Share,
    Comment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRecord {
    pub customer_id: String,
    pub channel: TouchpointChannel,
    pub event_type: EventType,
    pub timestamp: DateTime<Utc>,
    pub metadata: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportRow {
    pub customer_id: Option<String>,
    pub channel: Option<TouchpointChannel>,
    pub event_type: Option<EventType>,
    pub timestamp: Option<DateTime<Utc>>,
    pub metadata: Option<std::collections::BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub row: usize,
    pub field: String,
    pub message: String,
}

pub fn validate_event(row: &ImportRow) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if row.customer_id.as_deref().unwrap_or("").trim().is_empty() {
        issues.push(ValidationIssue {
            row: 0,
            field: "customer_id".into(),
            message: "customer_id is required".into(),
        });
    }
    if row.channel.is_none() {
        issues.push(ValidationIssue {
            row: 0,
            field: "channel".into(),
            message: "channel is required".into(),
        });
    }
    if row.event_type.is_none() {
        issues.push(ValidationIssue {
            row: 0,
            field: "event_type".into(),
            message: "event_type is required".into(),
        });
    }
    if row.timestamp.is_none() {
        issues.push(ValidationIssue {
            row: 0,
            field: "timestamp".into(),
            message: "timestamp is required".into(),
        });
    }
    issues
}

pub fn row_to_event(row: ImportRow) -> Option<EventRecord> {
    let customer_id = row.customer_id?;
    let channel = row.channel?;
    let event_type = row.event_type?;
    let timestamp = row.timestamp?;
    Some(EventRecord {
        customer_id,
        channel,
        event_type,
        timestamp,
        metadata: row.metadata.unwrap_or_default(),
    })
}

pub fn fingerprint(event: &EventRecord) -> u64 {
    let mut hasher = DefaultHasher::new();
    event.customer_id.hash(&mut hasher);
    std::mem::discriminant(&event.channel).hash(&mut hasher);
    std::mem::discriminant(&event.event_type).hash(&mut hasher);
    event.timestamp.timestamp_millis().hash(&mut hasher);
    for (k, v) in &event.metadata {
        k.hash(&mut hasher);
        v.hash(&mut hasher);
    }
    hasher.finish()
}
