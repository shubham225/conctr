use crate::database::{Database, wait};
use conctr_auth::{Account, AccountStore, Role, account_provisioner::SetupError};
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

type AccountRow = (String, String, String, String);

fn to_account((id, username, role, password_hash): AccountRow) -> io::Result<Account> {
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

    fn find_by_username(&self, username: &str) -> io::Result<Option<Account>> {
        wait(async {
            sqlx::query_as::<_, AccountRow>(
                "SELECT id, username, role, password_hash FROM conctr_accounts WHERE username = $1",
            )
            .bind(username)
            .fetch_optional(&self.db.pool)
            .await
            .map_err(unavailable)?
            .map(to_account)
            .transpose()
        })
    }

    fn create_session(&self, jti: &str, account: &Account, expires: u64) -> io::Result<bool> {
        wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            sqlx::query(
                "DELETE FROM conctr_sessions WHERE expires_at <= floor(extract(epoch FROM now()))",
            )
            .execute(&mut *tx)
            .await
            .map_err(unavailable)?;
            let inserted = sqlx::query(
                "INSERT INTO conctr_sessions (id, account_id, expires_at)
                 SELECT $1, id, $2 FROM conctr_accounts
                 WHERE id = $3 AND password_hash = $4 FOR SHARE",
            )
            .bind(jti)
            .bind(expires as i64)
            .bind(&account.id)
            .bind(&account.password_hash)
            .execute(&mut *tx)
            .await
            .map_err(unavailable)?
            .rows_affected();
            tx.commit().await.map_err(unavailable)?;
            Ok(inserted == 1)
        })
    }

    fn find_session(
        &self,
        jti: &str,
        account_id: &str,
        now: u64,
    ) -> io::Result<Option<(Account, u64)>> {
        wait(async {
            let row = sqlx::query_as::<_, (String, String, String, String, i64)>(
                "SELECT a.id, a.username, a.role, a.password_hash, s.expires_at
                 FROM conctr_sessions s JOIN conctr_accounts a ON a.id = s.account_id
                 WHERE s.id = $1 AND a.id = $2 AND s.expires_at > $3",
            )
            .bind(jti)
            .bind(account_id)
            .bind(now as i64)
            .fetch_optional(&self.db.pool)
            .await
            .map_err(unavailable)?;
            row.map(|(id, username, role, hash, expires)| {
                Ok((to_account((id, username, role, hash))?, expires as u64))
            })
            .transpose()
        })
    }

    fn renew_session(&self, jti: &str, expires: u64, now: u64) -> io::Result<bool> {
        wait(async {
            sqlx::query("UPDATE conctr_sessions SET expires_at = GREATEST(expires_at, $1) WHERE id = $2 AND expires_at > $3")
                .bind(expires as i64).bind(jti).bind(now as i64)
                .execute(&self.db.pool).await.map(|result| result.rows_affected() == 1).map_err(unavailable)
        })
    }

    fn delete_session(&self, jti: &str) -> io::Result<()> {
        wait(async {
            sqlx::query("DELETE FROM conctr_sessions WHERE id = $1")
                .bind(jti)
                .execute(&self.db.pool)
                .await
                .map(|_| ())
                .map_err(unavailable)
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
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            let changed = sqlx::query(
                "UPDATE conctr_accounts SET password_hash = $1 WHERE id = $2 AND username = $3 AND role = $4 AND password_hash = $5",
            )
                .bind(hash)
                .bind(&previous.id)
                .bind(&previous.username)
                .bind(role_name(previous.role))
                .bind(&previous.password_hash)
                .execute(&mut *tx)
                .await
                .map_err(unavailable)?.rows_affected();
            if changed == 1 {
                sqlx::query("DELETE FROM conctr_sessions WHERE account_id = $1")
                    .bind(&previous.id)
                    .execute(&mut *tx)
                    .await
                    .map_err(unavailable)?;
            }
            tx.commit().await.map_err(unavailable)?;
            Ok(changed)
        })?;
        if changed == 1 {
            Ok(())
        } else {
            Err(SetupError::Storage)
        }
    }
}
