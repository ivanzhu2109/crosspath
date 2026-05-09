mod analytics;
mod app_state;
mod auth;
mod handlers;
mod imports;
mod notifications;
mod routes;
mod view;

use actix_web::{web, App, HttpServer};
use app_state::AppState;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = web::Data::new(AppState::seeded());
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .configure(routes::configure)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
