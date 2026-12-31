use crate::database::{Database, wait};
use conctr_auth::{Account, AccountStore, Role, local_accounts::SetupError};
use sqlx::{Postgres, Transaction};
use std::io;

/// SQL account repository sharing the application database pool.
pub struct SqlAccounts {
    db: Database,
}

fn unavailable(_: sqlx::Error) -> io::Error {
    io::Error::other("Cannot access database account storage")
}

impl SqlAccounts {
    /// Use an initialized database as the account repository.
    pub fn new(db: Database) -> Self {
        Self { db }
    }
}

fn role_name(role: Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::Member => "member",
    }
}

async fn insert(tx: &mut Transaction<'_, Postgres>, account: &Account) -> io::Result<()> {
    // TODO: add updated account fields to the table
    sqlx::query(
        "INSERT INTO conctr_accounts (id, username, role, password_hash) VALUES ($1, $2, $3, $4)",
    )
    .bind(&account.id)
    .bind(&account.username)
    .bind(role_name(account.role))
    .bind(&account.password_hash)
    .execute(&mut **tx)
    .await
    .map_err(unavailable)?;
    Ok(())
}

impl AccountStore for SqlAccounts {
    fn provisioned(&self) -> io::Result<bool> {
        wait(async {
            sqlx::query_scalar("SELECT provisioned FROM conctr_auth_installation WHERE singleton")
                .fetch_one(&self.db.pool)
                .await
                .map_err(unavailable)
        })
    }

    fn load(&self) -> io::Result<Vec<Account>> {
        wait(async {
            let rows = sqlx::query_as::<_, (String, String, String, String)>(
                "SELECT id, username, role, password_hash FROM conctr_accounts",
            )
            .fetch_all(&self.db.pool)
            .await
            .map_err(unavailable)?;
            rows.into_iter()
                .map(|(id, username, role, password_hash)| {
                    let role = match role.as_str() {
                        "admin" => Role::Admin,
                        "member" => Role::Member,
                        _ => return Err(io::Error::other("Invalid stored account role")),
                    };
                    Ok(Account {
                        id,
                        username,
                        role,
                        password_hash,
                        avatar_url: None,
                        display_name: "Private Account".into(),
                        active: true,
                    })
                })
                .collect()
        })
    }

    fn create_member(&self, account: &Account) -> Result<(), SetupError> {
        wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            insert(&mut tx, account).await?;
            tx.commit().await.map_err(unavailable)
        })?;
        Ok(())
    }

    fn create_first(&self, account: &Account) -> Result<(), SetupError> {
        let claimed = wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            let claimed = sqlx::query("UPDATE conctr_auth_installation SET provisioned = true WHERE singleton AND NOT provisioned")
                .execute(&mut *tx).await.map_err(unavailable)?.rows_affected() == 1;
            if claimed {
                insert(&mut tx, account).await?;
            }
            tx.commit().await.map_err(unavailable)?;
            Ok(claimed)
        })?;
        if claimed {
            Ok(())
        } else {
            Err(SetupError::Denied)
        }
    }

    fn replace_hash(&self, previous: &Account, hash: &str) -> Result<(), SetupError> {
        let changed = wait(async {
            sqlx::query(
                "UPDATE conctr_accounts SET password_hash = $1 WHERE id = $2 AND username = $3 AND role = $4 AND password_hash = $5",
            )
                .bind(hash)
                .bind(&previous.id)
                .bind(&previous.username)
                .bind(role_name(previous.role))
                .bind(&previous.password_hash)
                .execute(&self.db.pool)
                .await
                .map(|result| result.rows_affected())
                .map_err(unavailable)
        })?;
        if changed == 1 {
            Ok(())
        } else {
            Err(SetupError::Storage)
        }
    }
}
