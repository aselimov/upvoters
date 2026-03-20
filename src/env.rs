use std::env;

#[derive(Clone)]
pub struct Env {
    pub postgres_connection_string: String,
    pub allowed_origins: Vec<String>,
    pub port: String,
}

impl Env {
    pub fn parse_env() -> Env {
        let postgres_connection_string = env::var("POSTGRES_CONNECTION_STRING")
            .expect("Missing POSTGRES_CONNECTION_STRING as an environment variable");

        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .expect("Missing ALLOWED_ORIGINS as an environment variable")
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();

        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string());

        Env {
            postgres_connection_string,
            allowed_origins,
            port,
        }
    }
}
