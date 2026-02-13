use crate::models::outputs::health::HealthOutput;
use crate::services::health::HealthService;
use axum::Json;
use axum::extract::State;

#[utoipa::path(
    get,
    path = "/",
    tag = "Health",
    responses(
        (status = 200, description = "Checks API status", body = HealthOutput)
    )
)]
pub async fn health_check(State(health_service): State<HealthService>) -> Json<HealthOutput> {
    let dto = health_service.check_status().await;
    let output: HealthOutput = dto.into();
    Json(output)
}

// ==========================================
// CONTROLLER UNIT TESTS
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::health::HealthService;
    use crate::settings::{ServerSettings, Settings};
    use std::sync::Arc;
    use crate::models::env::AppEnv;

    #[tokio::test]
    async fn test_health_check_handler() {
        let settings = Arc::new(Settings {
            env_name: AppEnv::Dev,
            server: ServerSettings {
                host: "127.0.0.1".to_string(),
                port: 8080,
            },
        });

        let expected_version = env!("CARGO_PKG_VERSION");

        let health_service = HealthService::new(settings);

        let response = health_check(State(health_service)).await;

        let inner_data = response.0;

        assert_eq!(inner_data.version, expected_version.to_string());
        assert_eq!(inner_data.is_alive, true);
        assert_eq!(inner_data.environment, AppEnv::Dev);
    }
}
