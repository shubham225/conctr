mod access;
mod teams;
pub use access::UserRow;

use crate::Database;
use conctr_core::{
    Audit, NewWorkspace, Permission, ServiceError, Workspace, WorkspaceChanges, WorkspaceColor,
    WorkspaceId, WorkspaceRepository,
};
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
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    name: String,
    description: String,
    owner_id: String,
    owner_name: String,
    public: bool,
    color: String,
    can_open: bool,
    created_by: Option<String>,
    created_on: i64,
    modified_by: Option<String>,
    modified_on: i64,
}

impl From<Row> for Workspace {
    fn from(row: Row) -> Self {
        Self {
            id: row.id.into(),
            name: row.name,
            description: row.description,
            owner: row.owner_id,
            owner_name: row.owner_name,
            public: row.public,
            color: WorkspaceColor::ALL
                .into_iter()
                .find(|choice| choice.key() == row.color)
                .unwrap_or_default(),
            can_open: row.can_open,
            audit: Audit {
                created_by: row.created_by,
                created_on: row.created_on,
                modified_by: row.modified_by,
                modified_on: row.modified_on,
            },
        }
    }
}

/// Every workspace as seen by account `$1`; `$2` is the open permission.
const VISIBLE: &str = "SELECT * FROM (
    SELECT w.id, w.name, w.description, w.owner_id, o.display_name AS owner_name, w.public,
        w.color,
        (a.role = 'admin' OR w.owner_id = a.id OR EXISTS (
            SELECT 1 FROM conctr_workspace_grants g WHERE g.workspace_id = w.id
            AND g.account_id = a.id AND g.permission = $2
        )) AS can_open,
        w.created_by, floor(extract(epoch FROM w.created_on))::bigint AS created_on,
        w.modified_by, floor(extract(epoch FROM w.modified_on))::bigint AS modified_on
    FROM conctr_workspaces w
    JOIN conctr_accounts o ON o.id = w.owner_id
    CROSS JOIN conctr_accounts a
    WHERE a.id = $1
) visible";

fn service_error(error: sqlx::Error) -> ServiceError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_foreign_key_violation())
    {
        ServiceError::Conflict("Remove this workspace's credentials before deleting it.")
    } else {
        ServiceError::Unavailable
    }
}

impl WorkspaceRepository for WorkspacesRepository {
    async fn list(
        &self,
        actor: &str,
        after: Option<WorkspaceId>,
        search: &str,
    ) -> Result<Vec<Workspace>, ServiceError> {
        let query = format!(
            "{VISIBLE} WHERE (public OR can_open) AND ($3::uuid IS NULL OR id > $3)
             AND strpos(lower(name), lower($4)) > 0 ORDER BY id LIMIT 51"
        );
        sqlx::query_as::<_, Row>(&query)
            .bind(actor)
            .bind(Permission::Read.key())
            .bind(after.map(Uuid::from))
            .bind(search)
            .fetch_all(&self.0.pool)
            .await
            .map(|rows| rows.into_iter().map(Into::into).collect())
            .map_err(service_error)
    }

    async fn find(&self, actor: &str, id: WorkspaceId) -> Result<Option<Workspace>, ServiceError> {
        let query = format!("{VISIBLE} WHERE id = $3");
        sqlx::query_as::<_, Row>(&query)
            .bind(actor)
            .bind(Permission::Read.key())
            .bind(Uuid::from(id))
            .fetch_optional(&self.0.pool)
            .await
            .map(|row| row.map(Into::into))
            .map_err(service_error)
    }

    async fn insert(
        &self,
        actor: &str,
        id: WorkspaceId,
        input: NewWorkspace,
    ) -> Result<(), ServiceError> {
        sqlx::query(
            "INSERT INTO conctr_workspaces
                (id, name, description, public, owner_id, color,
                 created_by, created_on, modified_by, modified_on)
             VALUES ($1, $2, $3, $4, $5, $6, $5, to_timestamp($7::bigint), $5, to_timestamp($7::bigint))",
        )
        .bind(Uuid::from(id))
        .bind(input.name)
        .bind(input.description)
        .bind(input.public)
        .bind(actor)
        .bind(input.color.key())
        .bind(crate::now())
        .execute(&self.0.pool)
        .await
        .map(drop)
        .map_err(service_error)
    }

    async fn update(
        &self,
        actor: &str,
        id: WorkspaceId,
        changes: WorkspaceChanges,
    ) -> Result<bool, ServiceError> {
        sqlx::query(
            "UPDATE conctr_workspaces SET name = COALESCE($2, name),
                description = COALESCE($3, description), public = COALESCE($4, public),
                color = COALESCE($5, color),
                modified_by = $6,
                modified_on = to_timestamp($7::bigint)
             WHERE id = $1",
        )
        .bind(Uuid::from(id))
        .bind(changes.name)
        .bind(changes.description)
        .bind(changes.public)
        .bind(changes.color.map(WorkspaceColor::key))
        .bind(actor)
        .bind(crate::now())
        .execute(&self.0.pool)
        .await
        .map(|result| result.rows_affected() == 1)
        .map_err(service_error)
    }

    async fn delete(&self, id: WorkspaceId) -> Result<bool, ServiceError> {
        sqlx::query("DELETE FROM conctr_workspaces WHERE id = $1")
            .bind(Uuid::from(id))
            .execute(&self.0.pool)
            .await
            .map(|result| result.rows_affected() == 1)
            .map_err(service_error)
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
