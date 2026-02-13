use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    Dev,
    Staging,
    Sandbox,
    Production,
}

impl std::fmt::Display for AppEnv {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let env_str = match self {
            AppEnv::Dev => "dev",
            AppEnv::Staging => "staging",
            AppEnv::Sandbox => "sandbox",
            AppEnv::Production => "production",
        };
        write!(f, "{}", env_str)
    }
}