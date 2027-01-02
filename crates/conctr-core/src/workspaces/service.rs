//! Workspace model, persistence contract and rules.
use super::{WorkspaceColor, WorkspaceId};
use crate::audit::{Audit, ServiceError, valid_description, valid_name};
use std::future::Future;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub name: String,
    pub description: String,
    /// Account ID of the owner.
    pub owner: String,
    pub owner_name: String,
    pub public: bool,
    pub color: WorkspaceColor,
    /// Whether the requesting account may open it.
    pub can_open: bool,
    pub audit: Audit,
}

#[derive(Debug, Clone)]
pub struct NewWorkspace {
    pub name: String,
    pub description: String,
    pub public: bool,
    pub color: WorkspaceColor,
}

/// Fields to change. `None` keeps the stored value.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceChanges {
    pub name: Option<String>,
    pub description: Option<String>,
    pub public: Option<bool>,
    pub color: Option<WorkspaceColor>,
}

/// What a database must provide for workspaces.
pub trait WorkspaceRepository: Send + Sync {
    /// Visible workspaces after the cursor, ordered by ID, at most 51.
    fn list(
        &self,
        actor: &str,
        after: Option<WorkspaceId>,
        search: &str,
    ) -> impl Future<Output = Result<Vec<Workspace>, ServiceError>> + Send;
    fn find(
        &self,
        actor: &str,
        id: WorkspaceId,
    ) -> impl Future<Output = Result<Option<Workspace>, ServiceError>> + Send;
    fn insert(
        &self,
        actor: &str,
        id: WorkspaceId,
        input: NewWorkspace,
    ) -> impl Future<Output = Result<(), ServiceError>> + Send;
    fn update(
        &self,
        actor: &str,
        id: WorkspaceId,
        changes: WorkspaceChanges,
    ) -> impl Future<Output = Result<bool, ServiceError>> + Send;
    fn delete(&self, id: WorkspaceId) -> impl Future<Output = Result<bool, ServiceError>> + Send;
}

// Callers authorize the actor before using these.

pub async fn list(
    repo: &impl WorkspaceRepository,
    actor: &str,
    after: Option<WorkspaceId>,
    search: &str,
) -> Result<Vec<Workspace>, ServiceError> {
    if search.chars().count() > 100 || search.contains('\0') {
        return Err(ServiceError::Invalid(
            "Search must be at most 100 characters.",
        ));
    }
    repo.list(actor, after, search.trim()).await
}

pub async fn get(
    repo: &impl WorkspaceRepository,
    actor: &str,
    id: WorkspaceId,
) -> Result<Workspace, ServiceError> {
    repo.find(actor, id).await?.ok_or(ServiceError::NotFound)
}

pub async fn create(
    repo: &impl WorkspaceRepository,
    actor: &str,
    mut input: NewWorkspace,
) -> Result<Workspace, ServiceError> {
    input.name = valid_name(&input.name)?;
    input.description = valid_description(&input.description)?;
    let id = WorkspaceId::from(Uuid::now_v7());
    repo.insert(actor, id, input).await?;
    get(repo, actor, id).await
}

pub async fn update(
    repo: &impl WorkspaceRepository,
    actor: &str,
    id: WorkspaceId,
    mut changes: WorkspaceChanges,
) -> Result<Workspace, ServiceError> {
    changes.name = changes.name.as_deref().map(valid_name).transpose()?;
    changes.description = changes
        .description
        .as_deref()
        .map(valid_description)
        .transpose()?;
    if !repo.update(actor, id, changes).await? {
        return Err(ServiceError::NotFound);
    }
    get(repo, actor, id).await
}

pub async fn delete(repo: &impl WorkspaceRepository, id: WorkspaceId) -> Result<(), ServiceError> {
    if repo.delete(id).await? {
        Ok(())
    } else {
        Err(ServiceError::NotFound)
    }
}
