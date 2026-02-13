use crate::models::env::AppEnv;

pub struct APIStatusDTO {
    pub version: String,
    pub is_alive: bool,
    pub environment: AppEnv,
}
