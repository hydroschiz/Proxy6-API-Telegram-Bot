use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
        pub admins: Vec<i64>,
        pub ip: String,
        pub database_url: String,
        pub api_base_url: String,
}

impl Config {
        pub fn from_env() -> Self {
                let admins = env::var("ADMINS")
                        .unwrap_or_default()
                        .split(",")
                        .filter_map(|s| s.trim().parse::<i64>().ok())
                        .collect();

                let ip = env::var("IP").unwrap_or_default();
                let database_url = env::var("DATABASE_URL")
                        .unwrap_or_else(|_| "sqlite://data/database.db".to_string());
                let api_base_url = env::var("API_BASE_URL")
                        .unwrap_or_else(|_| "https://px6.link/api/".to_string());

                Self { admins, ip, database_url, api_base_url }
        }
}