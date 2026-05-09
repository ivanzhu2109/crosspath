use actix_web::web;

use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(handlers::index)
        .service(handlers::healthz)
        .service(handlers::login)
        .service(handlers::import_events)
        .service(handlers::sample_import)
        .service(handlers::dashboard)
        .service(handlers::journeys)
        .service(handlers::track_event)
        .service(handlers::insights)
        .service(handlers::notifications)
        .service(handlers::funnels)
        .service(handlers::cohorts);
}
