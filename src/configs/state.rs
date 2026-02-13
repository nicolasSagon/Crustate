

use axum::extract::FromRef;
use std::sync::Arc;
use crate::settings::Settings;
use crate::services::health::HealthService;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub health_service: HealthService,
}

impl AppState {
    pub fn new(config: Arc<Settings>) -> Self {

        let health_service = HealthService::new(config.clone());
        Self {
            health_service,
        }
    }
}