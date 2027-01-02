use crate::{Database, database::wait};
use conctr_core::{CredentialId, CredentialMaterial, CredentialSummary, WorkspaceId};
use std::{io, path::Path};
use uuid::Uuid;

mod catalog;
mod names;
mod seal;
mod sharing;
pub use catalog::CatalogRow;
use seal::Seal;
pub use sharing::ShareRow;

/// PostgreSQL repository for target credentials, sharing the workspace pool.
pub struct CredentialsRepository {
    db: Database,
    seal: Seal,
}

type SummaryRow = (
    Uuid,
    String,
    String,
    String,
    String,
    Option<i64>,
    Option<i64>,
);

fn storage_error(_: sqlx::Error) -> io::Error {
    io::Error::other("Cannot access credential storage")
}

fn summary(
    (id, name, kind, description, identifier, created_on, modified_on): SummaryRow,
) -> io::Result<CredentialSummary> {
    Ok(CredentialSummary {
        id: id.into(),
        name,
        description,
        identifier,
        created_on,
        modified_on,
        kind: kind.parse().map_err(io::Error::other)?,
    })
}

impl CredentialsRepository {
    /// Open the repository with a protected key outside PostgreSQL.
    /// An empty catalog can create its first key at the supplied path.
    pub fn open(db: Database, key: &Path) -> io::Result<Self> {
        let seal = match Seal::open(key) {
            Ok(seal) => seal,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let populated: bool = wait(async {
                    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM conctr_credentials)")
                        .fetch_one(&db.pool)
                        .await
                        .map_err(storage_error)
                })?;
                if populated {
                    // A concurrent initializer may have published the key and written a row.
                    Seal::open(key)?
                } else {
                    Seal::create(key)?
                }
            }
            Err(error) => return Err(error),
        };
        Ok(Self { db, seal })
    }

    /// Read a bounded catalog page and the cursor for the next page.
    pub async fn list(
        &self,
        workspace: WorkspaceId,
        after: Option<CredentialId>,
        search: &str,
    ) -> io::Result<(Vec<CredentialSummary>, Option<CredentialId>)> {
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT id, name, kind, description, identifier,
                floor(extract(epoch FROM created_on))::bigint, floor(extract(epoch FROM modified_on))::bigint
             FROM conctr_credentials
             WHERE ($1::uuid IS NULL OR id < $1) AND workspace_id = $3 AND ($2 = '' OR strpos(lower(name), lower($2)) > 0)
             ORDER BY id DESC LIMIT 51",
        )
        .bind(after.map(Uuid::from))
        .bind(search)
        .bind(Uuid::from(workspace))
        .fetch_all(&self.db.pool)
        .await
        .map_err(storage_error)?;
        let more = rows.len() > 50;
        let page: Vec<_> = rows
            .into_iter()
            .take(50)
            .map(summary)
            .collect::<io::Result<_>>()?;
        let next = page.last().filter(|_| more).map(|row| row.id);
        Ok((page, next))
    }

    /// Create a catalog entry and encrypt its authentication material.
    pub async fn create(
        &self,
        actor: &str,
        workspace: WorkspaceId,
        name: &str,
        description: &str,
        identifier: &str,
        material: &CredentialMaterial,
    ) -> io::Result<CredentialSummary> {
        let name = conctr_core::credential_name(name).map_err(io::Error::other)?;
        material.validate().map_err(io::Error::other)?;
        let id = Uuid::now_v7();
        let sealed = self.seal.encrypt(id.into(), material)?;
        let mut transaction = self.name_transaction().await?;
        names::check_name(&mut transaction, workspace, name, None, false).await?;
        let row = sqlx::query_as::<_, SummaryRow>(
            "INSERT INTO conctr_credentials (id, name, kind, sealed_material, workspace_id, description, identifier,
                 created_by, created_on, modified_by, modified_on)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, to_timestamp($9::bigint), $8, to_timestamp($9::bigint))
             RETURNING id, name, kind, description, identifier, floor(extract(epoch FROM created_on))::bigint, floor(extract(epoch FROM modified_on))::bigint",
        )
        .bind(id)
        .bind(name)
        .bind(material.kind().as_str())
        .bind(sealed)
        .bind(Uuid::from(workspace)).bind(description).bind(identifier)
        .bind(actor).bind(crate::now())
        .fetch_one(&mut *transaction)
        .await
        .map_err(storage_error)?;
        transaction.commit().await.map_err(storage_error)?;
        summary(row)
    }

    /// Rename an entry and optionally replace its authentication material atomically.
    pub async fn update(
        &self,
        actor: &str,
        workspace: WorkspaceId,
        id: CredentialId,
        name: &str,
        description: Option<&str>,
        identifier: Option<&str>,
        material: Option<&CredentialMaterial>,
    ) -> io::Result<Option<CredentialSummary>> {
        let name = conctr_core::credential_name(name).map_err(io::Error::other)?;
        let (kind, sealed) = if let Some(material) = material {
            material.validate().map_err(io::Error::other)?;
            (
                Some(material.kind().as_str()),
                Some(self.seal.encrypt(id, material)?),
            )
        } else {
            (None, None)
        };
        let mut transaction = self.name_transaction().await?;
        let changed: Option<bool> = sqlx::query_scalar(
            "SELECT lower(name) <> lower($3) FROM conctr_credentials WHERE id = $1 AND workspace_id = $2",
        )
        .bind(Uuid::from(id))
        .bind(Uuid::from(workspace))
        .bind(name)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(storage_error)?;
        let Some(changed) = changed else {
            return Ok(None);
        };
        if changed {
            names::check_name(&mut transaction, workspace, name, Some(id), true).await?;
        }
        let row = sqlx::query_as::<_, SummaryRow>(
            "UPDATE conctr_credentials SET name = $2, kind = COALESCE($3, kind),
             description = COALESCE($6, description), identifier = COALESCE($7, CASE WHEN $4::bytea IS NULL THEN identifier ELSE '' END),
             sealed_material = COALESCE($4, sealed_material),
             modified_by = $8, modified_on = to_timestamp($9::bigint) WHERE id = $1 AND workspace_id = $5 RETURNING id, name, kind, description, identifier, floor(extract(epoch FROM created_on))::bigint, floor(extract(epoch FROM modified_on))::bigint",
        )
        .bind(Uuid::from(id)).bind(name).bind(kind).bind(sealed)
        .bind(Uuid::from(workspace)).bind(description).bind(identifier)
        .bind(actor).bind(crate::now())
        .fetch_optional(&mut *transaction).await.map_err(storage_error)?;
        transaction.commit().await.map_err(storage_error)?;
        row.map(summary).transpose()
    }

    /// Delete a credential by its stable reference.
    pub async fn delete(&self, workspace: WorkspaceId, id: CredentialId) -> io::Result<bool> {
        let mut transaction = self.name_transaction().await?;
        let result =
            sqlx::query("DELETE FROM conctr_credentials WHERE id = $1 AND workspace_id = $2")
                .bind(Uuid::from(id))
                .bind(Uuid::from(workspace))
                .execute(&mut *transaction)
                .await
                .map_err(storage_error)?;
        transaction.commit().await.map_err(storage_error)?;
        Ok(result.rows_affected() == 1)
    }

    /// Resolve an endpoint's credential reference for server-side execution.
    pub async fn material(
        &self,
        consumer: WorkspaceId,
        source: WorkspaceId,
        id: CredentialId,
    ) -> io::Result<Option<CredentialMaterial>> {
        let sealed: Option<Vec<u8>> =
            sqlx::query_scalar("SELECT sealed_material FROM conctr_credentials c WHERE id = $1 AND workspace_id = $2
                AND ($2 = $3 OR EXISTS (SELECT 1 FROM conctr_credential_shares s
                    WHERE s.source_id = c.workspace_id AND s.credential_id = c.id AND s.recipient_id = $3))")
                .bind(Uuid::from(id))
                .bind(Uuid::from(source))
                .bind(Uuid::from(consumer))
                .fetch_optional(&self.db.pool)
                .await
                .map_err(storage_error)?;
        sealed
            .map(|sealed| self.seal.decrypt(id, sealed))
            .transpose()
    }
}
