use crate::{Database, database::wait};
use conctr_core::{CredentialId, CredentialMaterial, CredentialSummary};
use std::{io, path::Path};
use uuid::Uuid;

mod seal;
use seal::Seal;

/// PostgreSQL repository for target credentials, sharing the workspace pool.
pub struct SqlCredentials {
    db: Database,
    seal: Seal,
}

type SummaryRow = (Uuid, String, String);

fn storage_error(_: sqlx::Error) -> io::Error {
    io::Error::other("Cannot access credential storage")
}

fn summary((id, name, kind): SummaryRow) -> io::Result<CredentialSummary> {
    Ok(CredentialSummary {
        id: id.into(),
        name,
        kind: kind.parse().map_err(io::Error::other)?,
    })
}

impl SqlCredentials {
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
        after: Option<CredentialId>,
        search: &str,
    ) -> io::Result<(Vec<CredentialSummary>, Option<CredentialId>)> {
        let rows = sqlx::query_as::<_, SummaryRow>(
            "SELECT id, name, kind FROM conctr_credentials
             WHERE ($1::uuid IS NULL OR id < $1) AND ($2 = '' OR strpos(lower(name), lower($2)) > 0)
             ORDER BY id DESC LIMIT 51",
        )
        .bind(after.map(Uuid::from))
        .bind(search)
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
        name: &str,
        material: &CredentialMaterial,
    ) -> io::Result<CredentialSummary> {
        let name = conctr_core::credential_name(name).map_err(io::Error::other)?;
        material.validate().map_err(io::Error::other)?;
        let id = Uuid::now_v7();
        let sealed = self.seal.encrypt(id.into(), material)?;
        let row = sqlx::query_as::<_, SummaryRow>(
            "INSERT INTO conctr_credentials (id, name, kind, sealed_material)
             VALUES ($1, $2, $3, $4) RETURNING id, name, kind",
        )
        .bind(id)
        .bind(name)
        .bind(material.kind().as_str())
        .bind(sealed)
        .fetch_one(&self.db.pool)
        .await
        .map_err(storage_error)?;
        summary(row)
    }

    /// Rename an entry and optionally replace its authentication material atomically.
    pub async fn update(
        &self,
        id: CredentialId,
        name: &str,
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
        sqlx::query_as::<_, SummaryRow>(
            "UPDATE conctr_credentials SET name = $2, kind = COALESCE($3, kind),
             sealed_material = COALESCE($4, sealed_material) WHERE id = $1 RETURNING id, name, kind",
        )
        .bind(Uuid::from(id)).bind(name).bind(kind).bind(sealed)
        .fetch_optional(&self.db.pool).await.map_err(storage_error)?
        .map(summary).transpose()
    }

    /// Delete a credential by its stable reference.
    pub async fn delete(&self, id: CredentialId) -> io::Result<bool> {
        sqlx::query("DELETE FROM conctr_credentials WHERE id = $1")
            .bind(Uuid::from(id))
            .execute(&self.db.pool)
            .await
            .map(|result| result.rows_affected() == 1)
            .map_err(storage_error)
    }

    /// Resolve an endpoint's credential reference for server-side execution.
    pub async fn material(&self, id: CredentialId) -> io::Result<Option<CredentialMaterial>> {
        let sealed: Option<Vec<u8>> =
            sqlx::query_scalar("SELECT sealed_material FROM conctr_credentials WHERE id = $1")
                .bind(Uuid::from(id))
                .fetch_optional(&self.db.pool)
                .await
                .map_err(storage_error)?;
        sealed
            .map(|sealed| self.seal.decrypt(id, sealed))
            .transpose()
    }
}
