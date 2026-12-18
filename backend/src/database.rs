use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use rand_core::OsRng;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    QuerySelect, Set, TransactionTrait,
};
use sea_orm_migration::MigratorTrait;
use uuid::Uuid;

use crate::{
    domain::Game,
    entities::{game, game_result, template, user},
    migrations::Migrator,
};

pub async fn initialize(db: &DatabaseConnection) -> anyhow::Result<()> {
    Migrator::up(db, None).await?;
    if user::Entity::find().count(db).await? == 0 {
        let username = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".into());
        let password = std::env::var("ADMIN_PASSWORD").map_err(|_| {
            anyhow::anyhow!("Set ADMIN_PASSWORD to create the initial admin account")
        })?;
        if password.len() < 8 {
            anyhow::bail!("ADMIN_PASSWORD must contain at least 8 characters");
        }
        let hash = Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map_err(|e| anyhow::anyhow!(e.to_string()))?
            .to_string();
        user::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set(username),
            password_hash: Set(hash),
        }
        .insert(db)
        .await?;
        if template::Entity::find().count(db).await? == 0 {
            // === 1) DEMO
            let source = include_str!("../examples/demo.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 2) dirty-dancing-leicht.json
            let source = include_str!("../examples/dirty-dancing-leicht.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 3) dirty-dancing-schwer.json
            let source = include_str!("../examples/dirty-dancing-schwer.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 4) dirty-dancing-ultimativ.json
            let source = include_str!("../examples/dirty-dancing-ultimativ.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 5) dirty-dancing-ultimativ2.json
            let source = include_str!("../examples/dirty-dancing-ultimativ2.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 6) walter-mitty.json
            let source = include_str!("../examples/walter-mitty.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 7) hochzeit-r+d.json
            let source = include_str!("../examples/hochzeit-r+d.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;

            // === 8) pulp-fiction.json
            let source = include_str!("../examples/pulp-fiction.json");
            template::ActiveModel {
                id: Set(Uuid::new_v4()),
                source: Set(source.into()),
                content: Set(serde_json::from_str(source)?),
                updated_at: Set(chrono::Utc::now()),
            }
            .insert(db)
            .await?;
        }
    }
    Ok(())
}

pub async fn active_game(
    db: &DatabaseConnection,
    user_id: Uuid,
) -> Result<Option<Game>, sea_orm::DbErr> {
    game::Entity::find()
        .filter(game::Column::UserId.eq(user_id))
        .one(db)
        .await?
        .map(|row| {
            serde_json::from_value(row.state).map_err(|e| sea_orm::DbErr::Custom(e.to_string()))
        })
        .transpose()
}

// Every game mutation, including a buzz, uses a PostgreSQL row lock. This also
// serializes concurrent requests from separate application processes.
pub async fn mutate_game<F>(
    db: &DatabaseConnection,
    game_id: Uuid,
    user_id: Option<Uuid>,
    mutate: F,
) -> Result<Game, crate::api::ApiError>
where
    F: FnOnce(&mut Game) -> Result<(), crate::api::ApiError>,
{
    let tx = db.begin().await?;
    let row = game::Entity::find_by_id(game_id)
        .lock_exclusive()
        .one(&tx)
        .await?
        .ok_or_else(|| crate::api::ApiError::not_found("game_missing"))?;
    if user_id.is_some_and(|id| id != row.user_id) {
        return Err(crate::api::ApiError::not_found("game_missing"));
    }
    let mut state: Game = serde_json::from_value(row.state.clone())?;
    mutate(&mut state)?;
    if state.finished {
        // The game ID makes each result unique. Archiving and removal share the
        // row lock and transaction, so retries cannot duplicate or lose results.
        game_result::ActiveModel {
            id: Set(game_id),
            user_id: Set(row.user_id),
            finished_at: Set(chrono::Utc::now()),
            quiz_title: Set(state.quiz.title.clone()),
            teams: Set(serde_json::Value::Array(
                state
                    .teams
                    .iter()
                    .map(|team| {
                        serde_json::json!({
                            "name": team.name, "score": team.score
                        })
                    })
                    .collect(),
            )),
        }
        .insert(&tx)
        .await?;
        game::Entity::delete_by_id(game_id).exec(&tx).await?;
    } else {
        let mut model: game::ActiveModel = row.into();
        model.state = Set(serde_json::to_value(&state)?);
        model.update(&tx).await?;
    }
    tx.commit().await?;
    Ok(state)
}
