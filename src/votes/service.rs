use super::{
    dto::{CreateVoteRequest, VoteResponse},
    repository::VoteRepository,
};

pub struct VoteService {
    repository: VoteRepository,
}

impl VoteService {
    pub fn new(repository: VoteRepository) -> Self {
        Self { repository }
    }
}
