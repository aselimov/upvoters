use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::votes::{
    dto::VotesAndDidVote,
    repository::{get_vote_count_for_slug, vote_exists},
};

pub async fn get_votes_and_voted(
    slug: &str,
    voter_id: &Uuid,
    db: &PgPool,
) -> Result<VotesAndDidVote> {
    let vote_count = get_vote_count_for_slug(slug, db).await?;
    let voted = vote_exists(slug, voter_id, db).await?;

    Ok(VotesAndDidVote { vote_count, voted })
}
