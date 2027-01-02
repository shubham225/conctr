use super::{CredentialsRepository, names, storage_error, summary};
use conctr_core::{CredentialId, CredentialSummary, Permission, WorkspaceId};
use std::io;
use uuid::Uuid;

/// Credential metadata and the identities and names of its source and recipient.
pub type ShareRow = (CredentialSummary, WorkspaceId, String, WorkspaceId, String);

impl CredentialsRepository {
    /// Return share metadata relative to the given workspace.
    pub async fn shares(
        &self,
        workspace: WorkspaceId,
        incoming: bool,
    ) -> io::Result<Vec<ShareRow>> {
        let rows = sqlx::query_as::<_, (super::SummaryRow, Uuid, String, Uuid, String)>(
            "SELECT ROW(c.id, c.name, c.kind, c.description, c.identifier, floor(extract(epoch FROM c.created_on))::bigint, floor(extract(epoch FROM c.modified_on))::bigint), source.id, source.name, recipient.id, recipient.name
             FROM conctr_credential_shares s
             JOIN conctr_credentials c ON c.id = s.credential_id AND c.workspace_id = s.source_id
             JOIN conctr_workspaces source ON source.id = s.source_id
             JOIN conctr_workspaces recipient ON recipient.id = s.recipient_id
             WHERE (CASE WHEN $2 THEN s.recipient_id ELSE s.source_id END) = $1
             ORDER BY c.name, c.id, recipient.id",
        )
        .bind(Uuid::from(workspace))
        .bind(incoming)
        .fetch_all(&self.db.pool)
        .await
        .map_err(storage_error)?;

        rows.into_iter()
            .map(|(record, source, source_name, recipient, recipient_name)| {
                Ok((
                    summary(record)?,
                    source.into(),
                    source_name,
                    recipient.into(),
                    recipient_name,
                ))
            })
            .collect()
    }

    /// Grant use of an owned credential to a workspace the grantor can discover.
    pub async fn grant_use(
        &self,
        source: WorkspaceId,
        id: CredentialId,
        recipient: WorkspaceId,
        actor: &str,
    ) -> io::Result<bool> {
        let mut transaction = self.name_transaction().await?;
        let candidate: Option<(String, bool)> = sqlx::query_as(
            "SELECT c.name, EXISTS (
                SELECT 1 FROM conctr_credential_shares s
                WHERE s.source_id = c.workspace_id AND s.credential_id = c.id AND s.recipient_id = w.id
             )
             FROM conctr_credentials c CROSS JOIN conctr_workspaces w CROSS JOIN conctr_accounts a
             WHERE c.workspace_id = $1 AND c.id = $2 AND w.id = $3 AND a.id = $4 AND w.id <> c.workspace_id
             AND (w.public OR w.owner_id = a.id OR a.role = 'admin' OR EXISTS (
                 SELECT 1 FROM conctr_workspace_grants g
                 WHERE g.workspace_id = w.id AND g.account_id = a.id AND g.permission = $5
             ))",
        )
        .bind(Uuid::from(source)).bind(Uuid::from(id)).bind(Uuid::from(recipient))
        .bind(actor).bind(Permission::Read.key())
        .fetch_optional(&mut *transaction).await.map_err(storage_error)?;
        let Some((name, already_shared)) = candidate else {
            return Ok(false);
        };
        if !already_shared {
            names::check_name(&mut transaction, recipient, &name, Some(id), false).await?;
            sqlx::query(
                "INSERT INTO conctr_credential_shares (source_id, credential_id, recipient_id, granted_by,
                     created_by, created_on, modified_by, modified_on)
                 VALUES ($1, $2, $3, $4, $4, to_timestamp($5::bigint), $4, to_timestamp($5::bigint)) ON CONFLICT DO NOTHING",
            )
            .bind(Uuid::from(source)).bind(Uuid::from(id)).bind(Uuid::from(recipient)).bind(actor).bind(crate::now())
            .execute(&mut *transaction).await.map_err(storage_error)?;
        }
        transaction.commit().await.map_err(storage_error)?;
        Ok(true)
    }

    /// Revoke use by the recipient workspace.
    pub async fn revoke_use(
        &self,
        source: WorkspaceId,
        id: CredentialId,
        recipient: WorkspaceId,
    ) -> io::Result<()> {
        let mut transaction = self.name_transaction().await?;
        sqlx::query("DELETE FROM conctr_credential_shares WHERE source_id = $1 AND credential_id = $2 AND recipient_id = $3")
            .bind(Uuid::from(source)).bind(Uuid::from(id)).bind(Uuid::from(recipient))
            .execute(&mut *transaction).await.map_err(storage_error)?;
        transaction.commit().await.map_err(storage_error)
    }
}
