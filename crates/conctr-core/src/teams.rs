//! Team model, storage contract and operations.
use crate::audit::{Audit, ServiceError, valid_description, valid_name};
use serde::{Deserialize, Serialize};
use std::future::Future;
use uuid::Uuid;

/// A member shown in a team's combined avatar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberPreview {
    pub display_name: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Team {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    /// Up to three randomly chosen members.
    pub members: Vec<MemberPreview>,
    pub audit: Audit,
}

#[derive(Debug, Clone)]
pub struct TeamInput {
    pub name: String,
    pub description: String,
}

impl TeamInput {
    fn validated(self) -> Result<Self, ServiceError> {
        Ok(Self {
            name: valid_name(&self.name)?,
            description: valid_description(&self.description)?,
        })
    }
}

/// What a database must provide for teams.
pub trait TeamRepository: Send + Sync {
    fn list_teams(&self) -> impl Future<Output = Result<Vec<Team>, ServiceError>> + Send;
    fn find_team(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<Team>, ServiceError>> + Send;
    fn insert_team(
        &self,
        actor: &str,
        id: Uuid,
        input: TeamInput,
    ) -> impl Future<Output = Result<(), ServiceError>> + Send;
    fn update_team(
        &self,
        actor: &str,
        id: Uuid,
        input: TeamInput,
    ) -> impl Future<Output = Result<bool, ServiceError>> + Send;
    fn delete_team(&self, id: Uuid) -> impl Future<Output = Result<bool, ServiceError>> + Send;
}

// Callers authorize the actor before using these.

pub async fn list(repo: &impl TeamRepository) -> Result<Vec<Team>, ServiceError> {
    repo.list_teams().await
}

pub async fn get(repo: &impl TeamRepository, id: Uuid) -> Result<Team, ServiceError> {
    repo.find_team(id).await?.ok_or(ServiceError::NotFound)
}

pub async fn create(
    repo: &impl TeamRepository,
    actor: &str,
    input: TeamInput,
) -> Result<Team, ServiceError> {
    let id = Uuid::now_v7();
    repo.insert_team(actor, id, input.validated()?).await?;
    get(repo, id).await
}

pub async fn update(
    repo: &impl TeamRepository,
    actor: &str,
    id: Uuid,
    input: TeamInput,
) -> Result<Team, ServiceError> {
    if !repo.update_team(actor, id, input.validated()?).await? {
        return Err(ServiceError::NotFound);
    }
    get(repo, id).await
}

pub async fn delete(repo: &impl TeamRepository, id: Uuid) -> Result<(), ServiceError> {
    if repo.delete_team(id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}
