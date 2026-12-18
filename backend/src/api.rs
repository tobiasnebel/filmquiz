use argon2::{Argon2, PasswordHash, PasswordVerifier};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::{Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
    TransactionTrait,
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    database,
    domain::{Action, Game, POINTS, TeamInput, parse_quiz},
    entities::{game, game_result, moderator_link, session, team_link, template, user},
};

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub secure_cookie: bool,
}

pub struct ApiError(pub StatusCode, pub String);
impl ApiError {
    pub fn not_found(code: &str) -> Self {
        Self(StatusCode::NOT_FOUND, code.into())
    }
    pub fn conflict(code: &str) -> Self {
        Self(StatusCode::CONFLICT, code.into())
    }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error": self.1}))).into_response()
    }
}
impl From<sea_orm::DbErr> for ApiError {
    fn from(error: sea_orm::DbErr) -> Self {
        tracing::error!(%error, "database operation failed");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "server_error".into())
    }
}
impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        tracing::error!(%error, "stored game is invalid");
        Self(StatusCode::INTERNAL_SERVER_ERROR, "server_error".into())
    }
}
type ApiResult<T> = Result<T, ApiError>;

fn session_id(headers: &HeaderMap) -> Option<Uuid> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|part| part.trim().strip_prefix("filmquiz_session="))
        .and_then(|token| Uuid::parse_str(token).ok())
}
async fn authenticated(state: &AppState, headers: &HeaderMap) -> ApiResult<user::Model> {
    let unauthorized = || ApiError(StatusCode::UNAUTHORIZED, "unauthorized".into());
    let token = session_id(headers).ok_or_else(unauthorized)?;
    let session = session::Entity::find_by_id(token)
        .one(&state.db)
        .await?
        .ok_or_else(unauthorized)?;
    if session.expires_at <= Utc::now() {
        return Err(unauthorized());
    }
    user::Entity::find_by_id(session.user_id)
        .one(&state.db)
        .await?
        .ok_or_else(unauthorized)
}
fn cookie(state: &AppState, token: &str, max_age: i64) -> String {
    format!(
        "filmquiz_session={token}; HttpOnly; SameSite=Strict; Path=/; Max-Age={max_age}{}",
        if state.secure_cookie { "; Secure" } else { "" }
    )
}

#[derive(Deserialize)]
pub struct Login {
    username: String,
    password: String,
}
pub async fn login(State(state): State<AppState>, Json(body): Json<Login>) -> ApiResult<Response> {
    let user = user::Entity::find()
        .filter(user::Column::Username.eq(body.username))
        .one(&state.db)
        .await?;
    // Verify a real Argon2 hash even for an unknown username to avoid a fast lookup path.
    let hash = user.as_ref().map(|u| u.password_hash.clone()).unwrap_or_else(||
        "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHRmb3J0ZXN0$LzPplLWpFSDJW7yR4QhVaVwPTHCwq7sO8aX9hYxkRp0".into());
    let valid = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).ok().is_some_and(|hash| {
            Argon2::default()
                .verify_password(body.password.as_bytes(), &hash)
                .is_ok()
        })
    })
    .await
    .unwrap_or(false);
    let Some(user) = user.filter(|_| valid) else {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "invalid_login".into()));
    };
    let token = Uuid::new_v4();
    session::Entity::delete_many()
        .filter(session::Column::ExpiresAt.lt(Utc::now()))
        .exec(&state.db)
        .await?;
    session::ActiveModel {
        id: Set(token),
        user_id: Set(user.id),
        expires_at: Set(Utc::now() + Duration::days(7)),
    }
    .insert(&state.db)
    .await?;
    Ok((
        [(
            header::SET_COOKIE,
            cookie(&state, &token.to_string(), 604800),
        )],
        Json(json!({"username": user.username})),
    )
        .into_response())
}
pub async fn me(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    Ok(Json(json!({"username": user.username})))
}
pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Response> {
    if let Some(token) = session_id(&headers) {
        session::Entity::delete_by_id(token).exec(&state.db).await?;
    }
    Ok((
        [(header::SET_COOKIE, cookie(&state, "", 0))],
        StatusCode::NO_CONTENT,
    )
        .into_response())
}

fn template_view(row: template::Model) -> Value {
    let valid = parse_quiz(&row.source).is_ok();
    json!({"id": row.id, "source": row.source, "valid": valid,
        "title": row.content.get("title").and_then(Value::as_str).unwrap_or(""), "updated_at": row.updated_at})
}
pub async fn templates(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    authenticated(&state, &headers).await?;
    let rows = template::Entity::find()
        .order_by_desc(template::Column::UpdatedAt)
        .all(&state.db)
        .await?;
    Ok(Json(json!(
        rows.into_iter().map(template_view).collect::<Vec<_>>()
    )))
}
#[derive(Deserialize)]
pub struct TemplateInput {
    source: String,
}
pub async fn create_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<TemplateInput>,
) -> ApiResult<Json<Value>> {
    authenticated(&state, &headers).await?;
    let row = template::ActiveModel {
        id: Set(Uuid::new_v4()),
        content: Set(serde_json::from_str(&body.source).unwrap_or(Value::Null)),
        source: Set(body.source),
        updated_at: Set(Utc::now()),
    }
    .insert(&state.db)
    .await?;
    Ok(Json(template_view(row)))
}
pub async fn update_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<TemplateInput>,
) -> ApiResult<Json<Value>> {
    authenticated(&state, &headers).await?;
    let row = template::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("template_missing"))?;
    let mut model: template::ActiveModel = row.into();
    model.content = Set(serde_json::from_str(&body.source).unwrap_or(Value::Null));
    model.source = Set(body.source);
    model.updated_at = Set(Utc::now());
    Ok(Json(template_view(model.update(&state.db).await?)))
}
pub async fn delete_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    authenticated(&state, &headers).await?;
    template::Entity::delete_by_id(id).exec(&state.db).await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn validate_template(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<TemplateInput>,
) -> ApiResult<Json<Value>> {
    authenticated(&state, &headers).await?;
    Ok(Json(json!({"valid": parse_quiz(&body.source).is_ok()})))
}

pub async fn active_game(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    Ok(Json(json!(
        database::active_game(&state.db, user.id)
            .await?
            .map(|g| g.view())
    )))
}

pub async fn game_history(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    let rows = game_result::Entity::find()
        .filter(game_result::Column::UserId.eq(user.id))
        .order_by_desc(game_result::Column::FinishedAt)
        .order_by_desc(game_result::Column::Id)
        .all(&state.db)
        .await?;
    Ok(Json(json!(
        rows.into_iter()
            .map(|row| json!({
                "id": row.id, "finished_at": row.finished_at,
                "quiz_title": row.quiz_title, "teams": row.teams
            }))
            .collect::<Vec<_>>()
    )))
}
#[derive(Deserialize)]
pub struct StartGame {
    template_id: Uuid,
    teams: Vec<TeamInput>,
}
pub async fn start_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<StartGame>,
) -> ApiResult<Json<Game>> {
    let user = authenticated(&state, &headers).await?;
    let tx = state.db.begin().await?;
    // Serialize starts for this user as well as relying on the unique DB constraint.
    use sea_orm::QuerySelect;
    user::Entity::find_by_id(user.id)
        .lock_exclusive()
        .one(&tx)
        .await?;
    if game::Entity::find()
        .filter(game::Column::UserId.eq(user.id))
        .one(&tx)
        .await?
        .is_some()
    {
        return Err(ApiError::conflict("active_game_exists"));
    }
    let template = template::Entity::find_by_id(body.template_id)
        .one(&tx)
        .await?
        .ok_or_else(|| ApiError::not_found("template_missing"))?;
    let quiz =
        parse_quiz(&template.source).map_err(|code| ApiError(StatusCode::BAD_REQUEST, code))?;
    let game =
        Game::new(quiz, body.teams).map_err(|code| ApiError(StatusCode::BAD_REQUEST, code))?;
    game::ActiveModel {
        id: Set(game.id),
        user_id: Set(user.id),
        state: Set(serde_json::to_value(&game)?),
    }
    .insert(&tx)
    .await?;
    for team in &game.teams {
        team_link::ActiveModel {
            token: Set(team.token),
            game_id: Set(game.id),
            team_id: Set(team.id),
        }
        .insert(&tx)
        .await?;
    }
    moderator_link::ActiveModel {
        token: Set(Uuid::new_v4()),
        game_id: Set(game.id),
    }
    .insert(&tx)
    .await?;
    tx.commit().await?;
    Ok(Json(game.view()))
}
pub async fn game_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<Action>,
) -> ApiResult<Json<Game>> {
    let user = authenticated(&state, &headers).await?;
    let game = database::mutate_game(&state.db, id, Some(user.id), |game| {
        game.apply(&body).map_err(|code| ApiError::conflict(&code))
    })
    .await?;
    Ok(Json(game.view()))
}
pub async fn abort_game(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<StatusCode> {
    let user = authenticated(&state, &headers).await?;
    // Delete takes the same row lock as updates. Link deletion is a DB cascade.
    let tx = state.db.begin().await?;
    use sea_orm::QuerySelect;
    let row = game::Entity::find_by_id(id)
        .lock_exclusive()
        .one(&tx)
        .await?
        .ok_or_else(|| ApiError::not_found("game_missing"))?;
    if row.user_id != user.id {
        return Err(ApiError::not_found("game_missing"));
    }
    game::Entity::delete_by_id(id).exec(&tx).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
pub async fn buzzer_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    let row = game::Entity::find_by_id(id)
        .filter(game::Column::UserId.eq(user.id))
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("game_missing"))?;
    let game: Game = serde_json::from_value(row.state)?;
    let team = game
        .winner
        .and_then(|id| game.teams.iter().find(|t| t.id == id));
    Ok(Json(
        json!({"round_id": game.round_id, "phase": game.phase, "team": team,
        "revision": game.revision}),
    ))
}
pub async fn team_exists(
    State(state): State<AppState>,
    Path(token): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let link = team_link::Entity::find_by_id(token)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("team_missing"))?;
    let row = game::Entity::find_by_id(link.game_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("team_missing"))?;
    let game: Game = serde_json::from_value(row.state)?;
    let team = game
        .teams
        .iter()
        .find(|team| team.id == link.team_id)
        .ok_or_else(|| ApiError::not_found("team_missing"))?;
    Ok(Json(json!({"exists": true, "name": team.name})))
}

pub async fn completed_answer(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, category, level)): Path<(Uuid, usize, usize)>,
) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    let row = game::Entity::find_by_id(id)
        .filter(game::Column::UserId.eq(user.id))
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("game_missing"))?;
    let game: Game = serde_json::from_value(row.state)?;
    if game.done.get(category).and_then(|row| row.get(level)) != Some(&true) {
        return Err(ApiError::conflict("answer_unavailable"));
    }
    let category = &game.quiz.categories[category];
    let question = &category.questions[level];
    Ok(Json(
        json!({"category": category.title, "points": POINTS[level],
        "answer": question.answer, "link": question.link}),
    ))
}

pub async fn moderator_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let user = authenticated(&state, &headers).await?;
    game::Entity::find_by_id(id)
        .filter(game::Column::UserId.eq(user.id))
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("game_missing"))?;
    let link = moderator_link::Entity::find()
        .filter(moderator_link::Column::GameId.eq(id))
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("game_missing"))?;
    Ok(Json(json!({"token": link.token})))
}

async fn moderator_game(state: &AppState, token: Uuid) -> ApiResult<Game> {
    let link = moderator_link::Entity::find_by_id(token)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("moderator_missing"))?;
    let row = game::Entity::find_by_id(link.game_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("moderator_missing"))?;
    Ok(serde_json::from_value(row.state)?)
}

pub async fn moderator_metadata(
    State(state): State<AppState>,
    Path(token): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let game = moderator_game(&state, token).await?;
    Ok(Json(json!({"title": game.quiz.title})))
}

pub async fn moderator_answers(
    State(state): State<AppState>,
    Path(token): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let game = moderator_game(&state, token).await?;
    Ok(Json(
        json!({"title": game.quiz.title, "categories": game.quiz.categories.iter().map(|category| {
        json!({"title": category.title, "questions": category.questions.iter().enumerate().map(|(level, question)| {
            json!({"points": POINTS[level], "question": question.question, "answer": question.answer, "link": question.link})
        }).collect::<Vec<_>>()})
    }).collect::<Vec<_>>()}),
    ))
}
pub async fn buzz(
    State(state): State<AppState>,
    Path(token): Path<Uuid>,
) -> ApiResult<Json<Value>> {
    let link = team_link::Entity::find_by_id(token)
        .one(&state.db)
        .await?
        .ok_or_else(|| ApiError::not_found("team_missing"))?;
    let mut accepted = false;
    database::mutate_game(&state.db, link.game_id, None, |game| {
        accepted = game.buzz(link.team_id);
        Ok(())
    })
    .await
    .map_err(|e| {
        if e.0 == StatusCode::NOT_FOUND {
            ApiError::not_found("team_missing")
        } else {
            e
        }
    })?;
    Ok(Json(json!({"accepted": accepted})))
}
pub async fn health(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    state.db.ping().await?;
    Ok(Json(json!({"status": "ok"})))
}
