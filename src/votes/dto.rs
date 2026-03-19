use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct VotesAndDidVote {
    pub vote_count: i64,
    pub voted: bool,
}
