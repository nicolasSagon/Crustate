use crate::dtos::health::APIStatusDTO;
use crate::settings::Settings;
use std::sync::Arc;

#[derive(Clone)]
pub struct HealthService {
    config: Arc<Settings>,
    app_version: String,
}

impl HealthService {
    pub fn new(config: Arc<Settings>) -> Self {
        let app_version = env!("CARGO_PKG_VERSION").to_string();
        Self {
            config,
            app_version,
        }
    }

    pub async fn check_status(&self) -> APIStatusDTO {
        APIStatusDTO {
            version: self.app_version.clone(),
            is_alive: true,
            environment: self.config.env_name.clone(),
        }
    }
}

// ==========================================
// SERVICE UNIT TESTS
// ==========================================
#[cfg(test)]
mod tests {
    use crate::models::env::AppEnv;
    use super::*;
    use crate::settings::ServerSettings;

    #[tokio::test]
    async fn test_check_status_returns_correct_dto() {
        let settings = Arc::new(Settings {
            env_name: AppEnv::Dev,
            server: ServerSettings {
                host: "127.0.0.1".to_string(),
                port: 8080,
            },
        });

        let expected_version = env!("CARGO_PKG_VERSION");
        let service = HealthService::new(settings);
        let result = service.check_status().await;

        assert_eq!(result.version, expected_version.to_string());
        assert!(result.is_alive);
        assert_eq!(result.environment, AppEnv::Dev);
    }
}
