//! PostgreSQL implementation of the core team contract.
use crate::WorkspacesRepository;
use conctr_core::{Audit, MemberPreview, ServiceError, Team, TeamInput, TeamRepository};
use uuid::Uuid;

impl WorkspacesRepository {
    async fn fetch_teams(&self, id: Option<Uuid>) -> Result<Vec<Team>, ServiceError> {
        let rows = sqlx::query_as::<_, TeamRow>(
            "SELECT id, name, description, created_by,
                floor(extract(epoch FROM created_on))::bigint AS created_on, modified_by,
                floor(extract(epoch FROM modified_on))::bigint AS modified_on
             FROM conctr_teams WHERE $1::uuid IS NULL OR id = $1 ORDER BY name",
        )
        .bind(id)
        .fetch_all(&self.0.pool)
        .await
        .map_err(error)?;
        let previews = sqlx::query_as::<_, (Uuid, String, Option<String>)>(
            "SELECT team_id, display_name, avatar_url FROM (
                SELECT m.team_id, a.display_name, a.avatar_url,
                    row_number() OVER (PARTITION BY m.team_id ORDER BY random()) AS position
                FROM conctr_team_members m JOIN conctr_accounts a ON a.id = m.account_id
                WHERE a.active AND ($1::uuid IS NULL OR m.team_id = $1)
             ) picked WHERE position <= 3",
        )
        .bind(id)
        .fetch_all(&self.0.pool)
        .await
        .map_err(error)?;
        Ok(rows
            .into_iter()
            .map(|row| Team {
                members: previews
                    .iter()
                    .filter(|(team, ..)| *team == row.id)
                    .map(|(_, display_name, avatar_url)| MemberPreview {
                        display_name: display_name.clone(),
                        avatar_url: avatar_url.clone(),
                    })
                    .collect(),
                id: row.id,
                name: row.name,
                description: row.description,
                audit: Audit {
                    created_by: row.created_by,
                    created_on: row.created_on,
                    modified_by: row.modified_by,
                    modified_on: row.modified_on,
                },
            })
            .collect())
    }
}

#[derive(sqlx::FromRow)]
struct TeamRow {
    id: Uuid,
    name: String,
    description: String,
    created_by: Option<String>,
    created_on: i64,
    modified_by: Option<String>,
    modified_on: i64,
}

fn error(error: sqlx::Error) -> ServiceError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        ServiceError::Conflict("A team with this name already exists.")
    } else {
        ServiceError::Unavailable
    }
}

impl TeamRepository for WorkspacesRepository {
    async fn list_teams(&self) -> Result<Vec<Team>, ServiceError> {
        self.fetch_teams(None).await
    }

    async fn find_team(&self, id: Uuid) -> Result<Option<Team>, ServiceError> {
        Ok(self.fetch_teams(Some(id)).await?.pop())
    }

    async fn insert_team(
        &self,
        actor: &str,
        id: Uuid,
        input: TeamInput,
    ) -> Result<(), ServiceError> {
        sqlx::query(
            "INSERT INTO conctr_teams (id, name, description, created_by, created_on, modified_by, modified_on)
             VALUES ($1, $2, $3, $4, to_timestamp($5::bigint), $4, to_timestamp($5::bigint))",
        )
        .bind(id)
        .bind(input.name)
        .bind(input.description)
        .bind(actor)
        .bind(crate::now())
        .execute(&self.0.pool)
        .await
        .map(drop)
        .map_err(error)
    }

    async fn update_team(
        &self,
        actor: &str,
        id: Uuid,
        input: TeamInput,
    ) -> Result<bool, ServiceError> {
        sqlx::query(
            "UPDATE conctr_teams SET name = $2, description = $3, modified_by = $4,
                 modified_on = to_timestamp($5::bigint)
             WHERE id = $1",
        )
        .bind(id)
        .bind(input.name)
        .bind(input.description)
        .bind(actor)
        .bind(crate::now())
        .execute(&self.0.pool)
        .await
        .map(|result| result.rows_affected() == 1)
        .map_err(error)
    }

    async fn delete_team(&self, id: Uuid) -> Result<bool, ServiceError> {
        sqlx::query("DELETE FROM conctr_teams WHERE id = $1")
            .bind(id)
            .execute(&self.0.pool)
            .await
            .map(|result| result.rows_affected() == 1)
            .map_err(error)
    }
}
