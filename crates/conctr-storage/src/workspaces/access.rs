use super::{WorkspacesRepository, unavailable};
use conctr_core::{Permission, WorkspaceId};
use std::io;
use uuid::Uuid;

/// One account row in the installation directory.
pub type UserRow = (String, String, bool, String, Option<String>, bool);

impl WorkspacesRepository {
    /// List local accounts: ID, username, admin flag, display name, avatar and active flag.
    pub async fn users(&self) -> io::Result<Vec<UserRow>> {
        sqlx::query_as(
            "SELECT id, username, role = 'admin', display_name, avatar_url, active
            FROM conctr_accounts ORDER BY username",
        )
        .fetch_all(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// List account IDs in a team.
    pub async fn team_members(&self, team: Uuid) -> io::Result<Vec<String>> {
        sqlx::query_scalar(
            "SELECT account_id FROM conctr_team_members WHERE team_id = $1 ORDER BY account_id",
        )
        .bind(team)
        .fetch_all(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// Add or remove a member from an installation team.
    pub async fn set_member(
        &self,
        actor: &str,
        team: Uuid,
        account: &str,
        enabled: bool,
    ) -> io::Result<()> {
        let statement = if enabled {
            "INSERT INTO conctr_team_members (team_id, account_id, created_by, created_on, modified_by, modified_on)
             VALUES ($1, $2, $3, to_timestamp($4::bigint), $3, to_timestamp($4::bigint)) ON CONFLICT DO NOTHING"
        } else {
            "DELETE FROM conctr_team_members WHERE team_id = $1 AND account_id = $2"
        };
        let mut query = sqlx::query(statement).bind(team).bind(account);
        if enabled {
            query = query.bind(actor).bind(crate::now());
        }
        query
            .execute(&self.0.pool)
            .await
            .map(drop)
            .map_err(unavailable)
    }

    /// List direct account grants.
    pub async fn user_grants(&self, workspace: WorkspaceId) -> io::Result<Vec<(String, String)>> {
        sqlx::query_as("SELECT account_id, permission FROM conctr_workspace_user_grants WHERE workspace_id = $1")
            .bind(Uuid::from(workspace)).fetch_all(&self.0.pool).await.map_err(unavailable)
    }

    /// List direct team grants.
    pub async fn team_grants(&self, workspace: WorkspaceId) -> io::Result<Vec<(Uuid, String)>> {
        sqlx::query_as(
            "SELECT team_id, permission FROM conctr_workspace_team_grants WHERE workspace_id = $1",
        )
        .bind(Uuid::from(workspace))
        .fetch_all(&self.0.pool)
        .await
        .map_err(unavailable)
    }

    /// Change a direct grant for a member account, returning whether it is editable.
    pub async fn set_user_grant(
        &self,
        actor: &str,
        workspace: WorkspaceId,
        account: &str,
        permission: Permission,
        enabled: bool,
    ) -> io::Result<bool> {
        let statement = if enabled {
            "WITH target AS (SELECT id FROM conctr_accounts WHERE id = $2 AND role <> 'admin'),
             changed AS (
                INSERT INTO conctr_workspace_user_grants
                    (workspace_id, account_id, permission, created_by, created_on, modified_by, modified_on)
                SELECT $1, id, $3, $4, to_timestamp($5::bigint), $4, to_timestamp($5::bigint) FROM target ON CONFLICT DO NOTHING
             )
             SELECT EXISTS(SELECT 1 FROM target)"
        } else {
            "WITH target AS (SELECT id FROM conctr_accounts WHERE id = $2 AND role <> 'admin'),
             changed AS (
                DELETE FROM conctr_workspace_user_grants g USING target
                WHERE g.workspace_id = $1 AND g.account_id = target.id AND g.permission = $3
             )
             SELECT EXISTS(SELECT 1 FROM target)"
        };
        let mut query = sqlx::query_scalar(statement)
            .bind(Uuid::from(workspace))
            .bind(account)
            .bind(permission.key());
        if enabled {
            query = query.bind(actor).bind(crate::now());
        }
        query.fetch_one(&self.0.pool).await.map_err(unavailable)
    }

    /// Add or remove a grant inherited by members of a team.
    pub async fn set_team_grant(
        &self,
        actor: &str,
        workspace: WorkspaceId,
        team: Uuid,
        permission: Permission,
        enabled: bool,
    ) -> io::Result<()> {
        let statement = if enabled {
            "INSERT INTO conctr_workspace_team_grants (workspace_id, team_id, permission, created_by, created_on, modified_by, modified_on)
             VALUES ($1, $2, $3, $4, to_timestamp($5::bigint), $4, to_timestamp($5::bigint)) ON CONFLICT DO NOTHING"
        } else {
            "DELETE FROM conctr_workspace_team_grants WHERE workspace_id = $1 AND team_id = $2 AND permission = $3"
        };
        let mut query = sqlx::query(statement)
            .bind(Uuid::from(workspace))
            .bind(team)
            .bind(permission.key());
        if enabled {
            query = query.bind(actor).bind(crate::now());
        }
        query
            .execute(&self.0.pool)
            .await
            .map(drop)
            .map_err(unavailable)
    }

    /// Transfer ownership when the caller is an installation administrator.
    pub async fn transfer(
        &self,
        workspace: WorkspaceId,
        actor: &str,
        owner: &str,
    ) -> io::Result<bool> {
        sqlx::query(
            "UPDATE conctr_workspaces SET owner_id = $3, modified_by = $2, modified_on = to_timestamp($4::bigint) WHERE id = $1
            AND EXISTS (SELECT 1 FROM conctr_accounts WHERE id = $2 AND role = 'admin')
            AND EXISTS (SELECT 1 FROM conctr_accounts WHERE id = $3)",
        )
        .bind(Uuid::from(workspace))
        .bind(actor)
        .bind(owner)
        .bind(crate::now())
        .execute(&self.0.pool)
        .await
        .map(|result| result.rows_affected() == 1)
        .map_err(unavailable)
    }
}
