use actix_web::{get, post, web, HttpResponse, Responder};
use chrono::Utc;
use crosspath_shared::{EventRecord, EventType, ImportRow, TouchpointChannel};
use serde::Deserialize;
use std::collections::BTreeMap;

use crate::{
    analytics::{self, FunnelDefinition},
    app_state::AppState,
    auth,
    imports::{self, ImportRequest},
    notifications::NotificationItem,
    view,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct TrackRequest {
    pub customer_id: String,
    pub channel: TouchpointChannel,
    pub event_type: EventType,
    pub metadata: Option<BTreeMap<String, String>>,
    pub user_id: String,
}

#[get("/")]
pub async fn index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(view::render_index())
}

#[get("/healthz")]
pub async fn healthz() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({ "status": "ok" }))
}

#[post("/api/login")]
pub async fn login(state: web::Data<AppState>, payload: web::Json<LoginRequest>) -> impl Responder {
    let mut users = state.users.lock().expect("users lock");
    let Some(user) = users.get_mut(&payload.username) else {
        return HttpResponse::Unauthorized()
            .json(serde_json::json!({ "error": "invalid credentials" }));
    };

    if auth::should_lock_out(user) {
        return HttpResponse::TooManyRequests()
            .json(serde_json::json!({ "error": "account locked", "until": user.locked_until }));
    }

    if auth::verify_password(user, &payload.password) {
        auth::clear_lockout(user);
        HttpResponse::Ok().json(serde_json::json!({
            "username": user.username,
            "role": user.role.clone(),
            "token": format!("session-{}", user.username),
        }))
    } else {
        auth::register_failure(user);
        HttpResponse::Unauthorized().json(serde_json::json!({ "error": "invalid credentials" }))
    }
}

#[post("/api/imports")]
pub async fn import_events(
    state: web::Data<AppState>,
    payload: web::Json<ImportRequest>,
) -> impl Responder {
    let outcome = imports::process_import(payload.into_inner());
    {
        let mut events = state.events.lock().expect("events lock");
        events.extend(outcome.accepted_events.iter().cloned());
    }

    let mut tray = state.notifications.lock().expect("notifications lock");
    tray.push(NotificationItem::new(
        "import-complete",
        &format!(
            "Import {} finished with {} accepted and {} rejected rows",
            outcome.report.source, outcome.report.accepted, outcome.report.rejected
        ),
        "imports",
    ));

    HttpResponse::Ok().json(outcome.report)
}

#[get("/api/dashboard")]
pub async fn dashboard(state: web::Data<AppState>) -> impl Responder {
    let events = state.events.lock().expect("events lock");
    HttpResponse::Ok().json(analytics::dashboard_summary(&events))
}

#[get("/api/journeys")]
pub async fn journeys(state: web::Data<AppState>) -> impl Responder {
    let events = state.events.lock().expect("events lock");
    HttpResponse::Ok().json(analytics::top_journeys(&events))
}

#[post("/api/events/track")]
pub async fn track_event(
    state: web::Data<AppState>,
    payload: web::Json<TrackRequest>,
) -> impl Responder {
    let mut events = state.events.lock().expect("events lock");
    let record = EventRecord {
        customer_id: payload.customer_id.clone(),
        channel: payload.channel.clone(),
        event_type: payload.event_type.clone(),
        timestamp: Utc::now(),
        metadata: payload.metadata.clone().unwrap_or_default(),
    };
    events.push(record);
    HttpResponse::Created().json(serde_json::json!({
        "status": "tracked",
        "user_id": payload.user_id,
    }))
}

#[get("/api/insights")]
pub async fn insights(
    state: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let bias = query
        .get("preference")
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(0.0);
    let events = state.events.lock().expect("events lock");
    HttpResponse::Ok().json(analytics::ranked_insights(&events, bias))
}

#[get("/api/notifications")]
pub async fn notifications(state: web::Data<AppState>) -> impl Responder {
    let tray = state.notifications.lock().expect("notifications lock");
    HttpResponse::Ok().json(tray.clone())
}

#[post("/api/imports/sample")]
pub async fn sample_import() -> impl Responder {
    let payload = ImportRequest {
        source: "sample-csv".into(),
        rows: vec![
            ImportRow {
                customer_id: Some("cust-900".into()),
                channel: Some(TouchpointChannel::Website),
                event_type: Some(EventType::Signup),
                timestamp: Some(Utc::now()),
                metadata: None,
            },
            ImportRow {
                customer_id: None,
                channel: Some(TouchpointChannel::Email),
                event_type: Some(EventType::PageView),
                timestamp: Some(Utc::now()),
                metadata: None,
            },
        ],
    };
    HttpResponse::Ok().json(imports::process_import(payload))
}

#[get("/api/funnels")]
pub async fn funnels(state: web::Data<AppState>) -> impl Responder {
    let events = state.events.lock().expect("events lock");
    let funnel = FunnelDefinition {
        name: "Signup to purchase".into(),
        steps: vec![
            "Signup".into(),
            "PageView".into(),
            "Click".into(),
            "Purchase".into(),
        ],
        shared: true,
    };
    HttpResponse::Ok().json(vec![analytics::analyze_funnel(&funnel, &events)])
}

#[get("/api/cohorts")]
pub async fn cohorts(
    state: web::Data<AppState>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> impl Responder {
    let granularity = query
        .get("granularity")
        .map(String::as_str)
        .unwrap_or("weekly");
    let events = state.events.lock().expect("events lock");
    HttpResponse::Ok().json(analytics::retention_grid(&events, granularity))
}
