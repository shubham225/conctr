use super::{CredentialsRepository, storage_error, summary};
use conctr_core::{CredentialId, CredentialSummary, Permission, WorkspaceId};
use std::io;
use uuid::Uuid;

/// A visible credential, its source, and share recipients visible to the caller.
pub struct CatalogRow {
    /// Credential summary.
    pub credential: CredentialSummary,
    /// Owning workspace.
    pub source: WorkspaceId,
    /// Name of the owning workspace.
    pub source_name: String,
    /// Recipients of shares issued by the current workspace.
    pub shared_with: Vec<(WorkspaceId, String)>,
}

impl CredentialsRepository {
    /// Search and paginate owned and shared credentials in one catalog.
    pub async fn catalog(
        &self,
        workspace: WorkspaceId,
        after: Option<CredentialId>,
        search: &str,
        allows: impl Fn(Permission) -> bool,
    ) -> io::Result<(Vec<CatalogRow>, Option<CredentialId>)> {
        let rows = sqlx::query_as::<_, (super::SummaryRow, Uuid, String, Vec<Uuid>, Vec<String>)>(
            "WITH visible AS (
                SELECT c.id, c.name, c.kind, c.workspace_id, c.description, c.identifier,
                    floor(extract(epoch FROM c.created_on))::bigint AS created_on,
                    floor(extract(epoch FROM c.modified_on))::bigint AS modified_on
                FROM conctr_credentials c
                WHERE ($2::uuid IS NULL OR c.id < $2) AND strpos(lower(c.name), lower($3)) > 0
                AND (
                    (c.workspace_id = $1 AND ($4 OR ($5 AND EXISTS (
                        SELECT 1 FROM conctr_credential_shares s WHERE s.source_id = $1 AND s.credential_id = c.id
                    ))))
                    OR ($6 AND EXISTS (
                        SELECT 1 FROM conctr_credential_shares s
                        WHERE s.source_id = c.workspace_id AND s.credential_id = c.id AND s.recipient_id = $1
                    ))
                )
                ORDER BY c.id DESC LIMIT 51
             )
             SELECT ROW(c.id, c.name, c.kind, c.description, c.identifier, c.created_on, c.modified_on), source.id, source.name,
                    COALESCE(recipients.ids, ARRAY[]::uuid[]), COALESCE(recipients.names, ARRAY[]::text[])
             FROM visible c
             JOIN conctr_workspaces source ON source.id = c.workspace_id
             LEFT JOIN LATERAL (
                 SELECT array_agg(w.id ORDER BY w.name, w.id) AS ids,
                        array_agg(w.name ORDER BY w.name, w.id) AS names
                 FROM conctr_credential_shares s JOIN conctr_workspaces w ON w.id = s.recipient_id
                 WHERE $5 AND s.source_id = $1 AND s.credential_id = c.id
             ) recipients ON true
             ORDER BY c.id DESC",
        )
        .bind(Uuid::from(workspace))
        .bind(after.map(Uuid::from))
        .bind(search)
        .bind(allows(Permission::ReadCredentials))
        .bind(allows(Permission::ShareCredentials))
        .bind(allows(Permission::UseCredentials))
        .fetch_all(&self.db.pool)
        .await
        .map_err(storage_error)?;
        let more = rows.len() > 50;
        let items = rows
            .into_iter()
            .take(50)
            .map(|(record, source, source_name, ids, names)| {
                Ok(CatalogRow {
                    credential: summary(record)?,
                    source: source.into(),
                    source_name,
                    shared_with: ids.into_iter().map(WorkspaceId::from).zip(names).collect(),
                })
            })
            .collect::<io::Result<Vec<_>>>()?;
        let next = items.last().filter(|_| more).map(|row| row.credential.id);
        Ok((items, next))
    }
}
