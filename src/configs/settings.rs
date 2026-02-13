use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;
use std::env;
use crate::models;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub env_name: models::env::AppEnv,
    pub server: ServerSettings,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerSettings {
    pub port: u16,
    pub host: String,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        // If there is no APP_ENV variable define in the system, we default to "dev"
        let run_env = env::var("APP_ENV").unwrap_or_else(|_| "dev".into());

        let builder = Config::builder()
            .add_source(File::with_name("configuration/base"))
            .add_source(File::with_name(&format!("configuration/{}", run_env)).required(false))
            // If the server define a variable that could be present inside the configuration file, we override the value
            .add_source(Environment::with_prefix("APP").separator("__"));
        builder.build()?.try_deserialize()
    }
}
