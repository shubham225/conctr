use super::{CredentialsRepository, storage_error};
use conctr_core::{CredentialId, WorkspaceId};
use sqlx::{PgConnection, Postgres, Transaction};
use std::io;
use uuid::Uuid;

// Owned credentials and incoming shares occupy the same workspace namespace.
const CREDENTIAL_NAMES_LOCK: i64 = 0x434f_4e43_5452_0001;

impl CredentialsRepository {
    pub(super) async fn name_transaction(&self) -> io::Result<Transaction<'_, Postgres>> {
        let mut transaction = self.db.pool.begin().await.map_err(storage_error)?;
        // Each collision check must see writes committed by the previous lock holder.
        sqlx::query("SET TRANSACTION ISOLATION LEVEL READ COMMITTED")
            .execute(&mut *transaction)
            .await
            .map_err(storage_error)?;
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(CREDENTIAL_NAMES_LOCK)
            .execute(&mut *transaction)
            .await
            .map_err(storage_error)?;
        Ok(transaction)
    }
}

pub(super) async fn check_name(
    connection: &mut PgConnection,
    workspace: WorkspaceId,
    name: &str,
    credential: Option<CredentialId>,
    check_recipients: bool,
) -> io::Result<()> {
    let taken: bool = sqlx::query_scalar(
        "WITH scope AS (
            SELECT $1::uuid AS workspace_id
            UNION
            SELECT recipient_id FROM conctr_credential_shares
            WHERE $4 AND source_id = $1 AND credential_id = $3
         )
         SELECT EXISTS (
            SELECT 1 FROM scope JOIN conctr_credentials c USING (workspace_id)
            WHERE c.id IS DISTINCT FROM $3 AND lower(c.name) = lower($2)
            UNION ALL
            SELECT 1 FROM scope
            JOIN conctr_credential_shares s ON s.recipient_id = scope.workspace_id
            JOIN conctr_credentials c ON c.workspace_id = s.source_id AND c.id = s.credential_id
            WHERE c.id IS DISTINCT FROM $3 AND lower(c.name) = lower($2)
         )",
    )
    .bind(Uuid::from(workspace))
    .bind(name)
    .bind(credential.map(Uuid::from))
    .bind(check_recipients)
    .fetch_one(connection)
    .await
    .map_err(storage_error)?;
    if taken {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "Credential name is already in use",
        ));
    }
    Ok(())
}
