mod configs;
mod controllers;
mod dtos;
mod models;
mod services;

use axum::{Router, routing::get};
use std::sync::Arc;
use utoipa::OpenApi;
use tower_http::services::ServeDir;
use utoipa_swagger_ui::SwaggerUi;
use crate::configs::{settings, state};

#[derive(OpenApi)]
#[openapi(
    paths(
        controllers::api::health::health_check
    ),
    components(
        schemas(models::outputs::health::HealthOutput)
    ),
    tags(
        (name = "Health", description = "Endpoints to check API health")
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let app_settings =
        settings::Settings::new().expect("Error loading configuration");

    let shared_config = Arc::new(app_settings);
    let app_state = state::AppState::new(shared_config.clone());

    println!(
        "🌍 Starting in environment: {}",
        shared_config.env_name.to_string()
    );

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs.json", ApiDoc::openapi()))
        .route("/admin", get(controllers::web::dashboard::render_dashboard))
        .route("/api", get(controllers::api::health::health_check))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(app_state);

    let address = format!(
        "{}:{}",
        shared_config.server.host, shared_config.server.port
    );
    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();

    println!("🚀 Server started on http://{}", address);
    println!("📚 Swagger UI available at http://{}/swagger-ui", address);

    axum::serve(listener, app).await.unwrap();
}
