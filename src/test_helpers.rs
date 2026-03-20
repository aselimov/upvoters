#[cfg(test)]
pub mod db {
    use sqlx::PgPool;

    const DEFAULT_CONNECTION_STRING: &str =
        "postgres://upvoters:password123@localhost:5432/upvoters";

    pub async fn test_pool() -> PgPool {
        let conn = std::env::var("POSTGRES_CONNECTION_STRING")
            .unwrap_or_else(|_| DEFAULT_CONNECTION_STRING.to_string());

        PgPool::connect(&conn)
            .await
            .expect("failed to connect to test database")
    }
}
