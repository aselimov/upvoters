use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

/// Struct representing a vote request
#[derive(Debug, Deserialize)]
pub struct VoteRequest {
    pub title: Option<String>,
}

/// Struct representing a single vote (row) in the votes table
#[derive(Debug, FromRow)]
pub struct Vote {
    pub slug: String,
    pub voter_id: Uuid,
    pub created_at: DateTime<Utc>,
}

/// Struct representing the best slug posts
#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct BestSlugs {
    pub slug: String,
    pub vote_count: i64,
    pub title: String,
}
