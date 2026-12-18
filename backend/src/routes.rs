use crate::api::{self, AppState};
use axum::{
    Router,
    http::{HeaderValue, header},
    routing::{get, post},
};
use tower_http::{
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

pub fn router(state: AppState, frontend_dir: &str) -> Router {
    let api = Router::new()
        .route("/health", get(api::health))
        .route("/login", post(api::login))
        .route("/logout", post(api::logout))
        .route("/me", get(api::me))
        .route("/templates", get(api::templates).post(api::create_template))
        .route("/templates/validate", post(api::validate_template))
        .route(
            "/templates/{id}",
            axum::routing::put(api::update_template).delete(api::delete_template),
        )
        .route("/games/active", get(api::active_game))
        .route("/games/history", get(api::game_history))
        .route("/games", post(api::start_game))
        .route("/games/{id}", axum::routing::delete(api::abort_game))
        .route("/games/{id}/actions", post(api::game_action))
        .route("/games/{id}/buzzer-state", get(api::buzzer_state))
        .route(
            "/games/{id}/answers/{category}/{level}",
            get(api::completed_answer),
        )
        .route("/games/{id}/moderator-link", get(api::moderator_token))
        .route("/buzzer/{token}", get(api::team_exists).post(api::buzz))
        .route("/moderator/{token}", get(api::moderator_metadata))
        .route("/moderator/{token}/answers", get(api::moderator_answers))
        .fallback(|| async {
            (
                axum::http::StatusCode::NOT_FOUND,
                axum::Json(serde_json::json!({"error": "not_found"})),
            )
        })
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ));
    Router::new()
        .nest("/api", api)
        .fallback_service(
            ServeDir::new(frontend_dir)
                .not_found_service(ServeFile::new(format!("{frontend_dir}/index.html"))),
        )
        .layer(TraceLayer::new_for_http())
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .with_state(state)
}
