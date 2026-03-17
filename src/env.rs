use std::env;

#[derive(Clone)]
pub struct Env {
    pub postgres_connection_string: String,
}

impl Env {
    pub fn parse_env() -> Env {
        let postgres_connection_string = env::var("POSTGRES_CONNECTION_STRING")
            .expect("Missing POSTGRES_CONNECTION_STRING as an environment variable");

        Env {
            postgres_connection_string,
        }
    }
}
