use sqlx::PgPool;

use crate::env::Env;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub env: Env,
}

impl AppState {
    pub async fn new() -> Self {
        let env = Env::parse_env();
        let db = sqlx::PgPool::connect(&env.postgres_connection_string)
            .await
            .expect("Unable to connect to postgres db");
        AppState { db, env }
    }
}
