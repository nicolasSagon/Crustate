use serde::Serialize;
use crate::dtos::health::APIStatusDTO;
use utoipa::ToSchema;
use crate::models::env::AppEnv;

#[derive(Serialize, ToSchema)]
pub struct HealthOutput {
    #[schema(example = "1.0.0")]
    pub version: String,

    #[serde(rename = "isAlive")]
    #[schema(example = true)]
    pub is_alive: bool,

    #[schema(example = "production")]
    pub environment: AppEnv,
}

impl From<APIStatusDTO> for HealthOutput {
    fn from(dto: APIStatusDTO) -> Self {
        Self {
            version: dto.version,
            is_alive: dto.is_alive,
            environment: dto.environment,
        }
    }
}