use chrono::{Duration, Utc};
use crosspath_shared::{EventRecord, EventType, Role, TouchpointChannel};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use crate::{auth::UserAccount, notifications::NotificationItem};

pub struct AppState {
    pub users: Mutex<HashMap<String, UserAccount>>,
    pub events: Mutex<Vec<EventRecord>>,
    pub notifications: Mutex<Vec<NotificationItem>>,
}

impl AppState {
    pub fn seeded() -> Self {
        let now = Utc::now();
        let mut users = HashMap::new();
        users.insert(
            "admin".into(),
            UserAccount::new("admin", "crosspath123", Role::Admin),
        );
        users.insert(
            "analyst".into(),
            UserAccount::new("analyst", "crosspath123", Role::Analyst),
        );
        users.insert(
            "viewer".into(),
            UserAccount::new("viewer", "crosspath123", Role::Viewer),
        );

        let mut events = Vec::new();
        for idx in 0..18 {
            let channel = match idx % 4 {
                0 => TouchpointChannel::Website,
                1 => TouchpointChannel::Email,
                2 => TouchpointChannel::MobileApp,
                _ => TouchpointChannel::InStore,
            };
            let event_type = match idx % 5 {
                0 => EventType::Signup,
                1 => EventType::PageView,
                2 => EventType::Click,
                3 => EventType::Purchase,
                _ => EventType::Abandonment,
            };
            let mut metadata = BTreeMap::new();
            metadata.insert("campaign".into(), format!("spring-{}", idx % 3));
            events.push(EventRecord {
                customer_id: format!("cust-{:03}", idx % 6),
                channel,
                event_type,
                timestamp: now - Duration::minutes((idx * 13) as i64),
                metadata,
            });
        }

        Self {
            users: Mutex::new(users),
            events: Mutex::new(events),
            notifications: Mutex::new(vec![NotificationItem::new(
                "import-ready",
                "Imports are available for review",
                "system",
            )]),
        }
    }
}
