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

#[derive(sqlx::FromRow)]
struct AccountRow {
    id: String,
    username: String,
    role: String,
    password_hash: String,
    avatar_url: Option<String>,
    display_name: String,
    active: bool,
}

fn to_account(row: AccountRow) -> io::Result<Account> {
    let role = match row.role.as_str() {
        "admin" => Role::Admin,
        "member" => Role::Member,
        _ => return Err(io::Error::other("Invalid stored account role")),
    };
    Ok(Account {
        id: row.id,
        username: row.username,
        role,
        password_hash: row.password_hash,
        avatar_url: row.avatar_url,
        display_name: row.display_name,
        active: row.active,
    })
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    #[sqlx(flatten)]
    account: AccountRow,
    expires_at: i64,
}

async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    account: &Account,
    actor: &str,
) -> io::Result<()> {
    sqlx::query(
        "INSERT INTO conctr_accounts (id, username, role, password_hash, avatar_url, display_name, active,
             created_by, created_on, modified_by, modified_on)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, to_timestamp($9::bigint), $8, to_timestamp($9::bigint))",
    )
    .bind(&account.id)
    .bind(&account.username)
    .bind(role_name(account.role))
    .bind(&account.password_hash)
    .bind(&account.avatar_url)
    .bind(&account.display_name)
    .bind(account.active)
    .bind(actor)
    .bind(crate::now())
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
                "SELECT id, username, role, password_hash, avatar_url, display_name, active
                 FROM conctr_accounts WHERE username = $1",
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
            sqlx::query("DELETE FROM conctr_sessions WHERE expires_at <= now()")
                .execute(&mut *tx)
                .await
                .map_err(unavailable)?;
            let inserted = sqlx::query(
                "INSERT INTO conctr_sessions (id, account_id, expires_at, created_by, created_on, modified_by, modified_on)
                 SELECT $1, id, to_timestamp($2::bigint), id, to_timestamp($5::bigint), id, to_timestamp($5::bigint) FROM conctr_accounts
                 WHERE id = $3 AND password_hash = $4 AND active FOR SHARE",
            )
            .bind(jti)
            .bind(expires as i64)
            .bind(&account.id)
            .bind(&account.password_hash)
            .bind(crate::now())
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
            let row = sqlx::query_as::<_, SessionRow>(
                "SELECT a.id, a.username, a.role, a.password_hash, a.avatar_url,
                        a.display_name, a.active,
                        floor(extract(epoch FROM s.expires_at))::bigint AS expires_at
                 FROM conctr_sessions s JOIN conctr_accounts a ON a.id = s.account_id
                 WHERE s.id = $1 AND a.id = $2 AND s.expires_at > to_timestamp($3::bigint) AND a.active",
            )
            .bind(jti)
            .bind(account_id)
            .bind(now as i64)
            .fetch_optional(&self.db.pool)
            .await
            .map_err(unavailable)?;
            row.map(|row| Ok((to_account(row.account)?, row.expires_at as u64)))
                .transpose()
        })
    }

    fn renew_session(&self, jti: &str, expires: u64, now: u64) -> io::Result<bool> {
        wait(async {
            sqlx::query("UPDATE conctr_sessions SET expires_at = GREATEST(expires_at, to_timestamp($1::bigint)),
                     modified_by = account_id, modified_on = to_timestamp($4::bigint)
                 WHERE id = $2 AND expires_at > to_timestamp($3::bigint)")
                .bind(expires as i64).bind(jti).bind(now as i64).bind(crate::now())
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

    fn create_member(&self, actor: &str, account: &Account) -> Result<(), SetupError> {
        wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            insert(&mut tx, account, actor).await?;
            tx.commit().await.map_err(unavailable)
        })?;
        Ok(())
    }

    fn create_first(&self, account: &Account) -> Result<(), SetupError> {
        let claimed = wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            let claimed = sqlx::query(
                "UPDATE conctr_auth_installation SET provisioned = true,
                     modified_by = $1, modified_on = to_timestamp($2::bigint)
                 WHERE singleton AND NOT provisioned",
            )
            .bind(&account.id)
            .bind(crate::now())
            .execute(&mut *tx)
            .await
            .map_err(unavailable)?
            .rows_affected()
                == 1;
            if claimed {
                insert(&mut tx, account, &account.id).await?;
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

    fn update_profile(
        &self,
        account_id: &str,
        display_name: &str,
        avatar_url: Option<&str>,
    ) -> Result<(), SetupError> {
        let changed = wait(async {
            sqlx::query(
                "UPDATE conctr_accounts SET display_name = $1, avatar_url = $2, modified_by = $3,
                     modified_on = to_timestamp($4::bigint)
                 WHERE id = $3 AND active",
            )
            .bind(display_name)
            .bind(avatar_url)
            .bind(account_id)
            .bind(crate::now())
            .execute(&self.db.pool)
            .await
            .map(|result| result.rows_affected())
            .map_err(unavailable)
        })?;
        if changed == 1 {
            Ok(())
        } else {
            Err(SetupError::Denied)
        }
    }

    fn set_active(&self, actor: &str, account_id: &str, active: bool) -> Result<(), SetupError> {
        let changed = wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            let changed = sqlx::query(
                "UPDATE conctr_accounts SET active = $1, modified_by = $3,
                     modified_on = to_timestamp($4::bigint)
                 WHERE id = $2 AND role = 'member'",
            )
            .bind(active)
            .bind(account_id)
            .bind(actor)
            .bind(crate::now())
            .execute(&mut *tx)
            .await
            .map_err(unavailable)?
            .rows_affected();
            if changed == 1 && !active {
                sqlx::query("DELETE FROM conctr_sessions WHERE account_id = $1")
                    .bind(account_id)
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
            Err(SetupError::Denied)
        }
    }

    fn replace_hash(&self, previous: &Account, hash: &str) -> Result<(), SetupError> {
        let changed = wait(async {
            let mut tx = self.db.pool.begin().await.map_err(unavailable)?;
            let changed = sqlx::query(
                "UPDATE conctr_accounts SET password_hash = $1, modified_by = $2,
                     modified_on = to_timestamp($6::bigint)
                 WHERE id = $2 AND username = $3 AND role = $4 AND password_hash = $5",
            )
            .bind(hash)
            .bind(&previous.id)
            .bind(&previous.username)
            .bind(role_name(previous.role))
            .bind(&previous.password_hash)
            .bind(crate::now())
            .execute(&mut *tx)
            .await
            .map_err(unavailable)?
            .rows_affected();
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
