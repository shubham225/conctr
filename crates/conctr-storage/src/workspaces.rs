mod access;
pub use access::UserRow;

use crate::Database;
use conctr_core::{Permission, WorkspaceColor, WorkspaceId};
use std::io;
use uuid::Uuid;

/// PostgreSQL workspace and access repository.
#[derive(Clone)]
pub struct WorkspacesRepository(Database);

/// Access facts for one workspace and account.
pub struct WorkspaceAccess {
    administrator: bool,
    owner: bool,
    permissions: Vec<String>,
}

impl WorkspaceAccess {
    /// Whether the account can transfer workspace ownership.
    pub fn can_transfer_ownership(&self) -> bool {
        self.administrator
    }

    /// Evaluate a workspace capability with the workspace-open prerequisite.
    pub fn allows(&self, permission: Permission) -> bool {
        if permission.administrator_only() {
            return self.administrator;
        }
        self.administrator
            || self.owner
            || (self.permissions.iter().any(|p| p == Permission::Read.key())
                && self.permissions.iter().any(|p| p == permission.key()))
    }
}

/// Workspace summary and whether the caller can open it.
pub type WorkspaceRow = (Uuid, String, String, bool, bool, String);

fn unavailable(_: sqlx::Error) -> io::Error {
    io::Error::other("Cannot access workspace storage")
}

impl WorkspacesRepository {
    /// Use the installation database.
    pub fn new(database: Database) -> Self {
        Self(database)
    }

    /// Resolve current authority from the account and membership records.
    pub async fn access(
        &self,
        id: WorkspaceId,
        actor: &str,
    ) -> io::Result<Option<WorkspaceAccess>> {
        sqlx::query_as::<_, (bool, bool, Vec<String>)>(
            "SELECT a.role = 'admin', w.owner_id = a.id,
                ARRAY(SELECT DISTINCT permission FROM conctr_workspace_grants g
                      WHERE g.workspace_id = w.id AND g.account_id = a.id)
             FROM conctr_workspaces w CROSS JOIN conctr_accounts a
             WHERE w.id = $1 AND a.id = $2",
        )
        .bind(Uuid::from(id))
        .bind(actor)
        .fetch_optional(&self.0.pool)
        .await
        .map(|row| {
            row.map(|(administrator, owner, permissions)| WorkspaceAccess {
                administrator,
                owner,
                permissions,
            })
        })
        .map_err(unavailable)
    }

    /// Page through accessible or discoverable workspaces.
    pub async fn list(
        &self,
        actor: &str,
        after: Option<WorkspaceId>,
        search: &str,
    ) -> io::Result<Vec<WorkspaceRow>> {
        sqlx::query_as(
            "SELECT * FROM (
                SELECT w.id, w.name, w.description, w.public,
                    (a.role = 'admin' OR w.owner_id = a.id OR EXISTS (
                        SELECT 1 FROM conctr_workspace_grants g WHERE g.workspace_id = w.id
                        AND g.account_id = a.id AND g.permission = $4
                    )) AS can_open, w.color
                FROM conctr_workspaces w CROSS JOIN conctr_accounts a
                WHERE a.id = $1 AND ($2::uuid IS NULL OR w.id > $2)
                    AND strpos(lower(w.name), lower($3)) > 0
             ) visible WHERE public OR can_open ORDER BY id LIMIT 51",
        )
        .bind(actor)
        .bind(after.map(Uuid::from))
        .bind(search)
        .bind(Permission::Read.key())
        .fetch_all(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// Create the workspace with its owner in one statement.
    pub async fn create(
        &self,
        actor: &str,
        name: &str,
        description: &str,
        public: bool,
        color: WorkspaceColor,
    ) -> io::Result<WorkspaceRow> {
        sqlx::query_as(
            "INSERT INTO conctr_workspaces (id, name, description, public, owner_id, created_by, color)
             VALUES ($1, $2, $3, $4, $5, $5, $6) RETURNING id, name, description, public, true, color",
        )
        .bind(Uuid::now_v7())
        .bind(name)
        .bind(description)
        .bind(public)
        .bind(actor)
        .bind(color.key())
        .fetch_one(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// Fetch the overview of an already-authorized workspace.
    pub async fn overview(&self, id: WorkspaceId) -> io::Result<Option<WorkspaceRow>> {
        sqlx::query_as(
            "SELECT id, name, description, public, true, color FROM conctr_workspaces WHERE id = $1",
        )
        .bind(Uuid::from(id))
        .fetch_optional(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// Update the supplied fields of an already-authorized workspace.
    pub async fn update(
        &self,
        id: WorkspaceId,
        name: Option<&str>,
        description: Option<&str>,
        public: Option<bool>,
        color: Option<WorkspaceColor>,
    ) -> io::Result<Option<WorkspaceRow>> {
        sqlx::query_as(
            "UPDATE conctr_workspaces SET name = COALESCE($2, name),
                description = COALESCE($3, description), public = COALESCE($4, public),
                color = COALESCE($5, color)
             WHERE id = $1 RETURNING id, name, description, public, true, color",
        )
        .bind(Uuid::from(id))
        .bind(name)
        .bind(description)
        .bind(public)
        .bind(color.map(WorkspaceColor::key))
        .fetch_optional(&self.0.pool)
        .await
        .map_err(unavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_administration_requires_installation_admin_with_legacy_grants() {
        for owner in [false, true] {
            let access = WorkspaceAccess {
                administrator: false,
                owner,
                permissions: Permission::ALL
                    .iter()
                    .map(|permission| permission.key().into())
                    .collect(),
            };
            assert!(access.allows(Permission::Read));
            assert!(access.allows(Permission::CreateCredentials));
            assert!(!access.allows(Permission::Update));
            assert!(!access.allows(Permission::Visibility));
            assert!(!access.allows(Permission::ManageAccess));
            assert!(!access.can_transfer_ownership());
        }
    }
}
