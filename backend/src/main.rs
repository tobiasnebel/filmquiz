use filmquiz::{api::AppState, database, routes};
use sea_orm::Database;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    dotenvy::from_filename("../.env").ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "filmquiz=info,tower_http=info".into()),
        )
        .init();
    let database_url = std::env::var("DATABASE_URL")?;
    let db = Database::connect(database_url).await?;
    database::initialize(&db).await?;
    let state = AppState {
        db,
        secure_cookie: std::env::var("COOKIE_SECURE").is_ok_and(|v| v == "true"),
    };
    let frontend = std::env::var("FRONTEND_DIR").unwrap_or_else(|_| "../frontend/dist".into());
    let address = std::env::var("BIND_ADDRESS").unwrap_or_else(|_| "0.0.0.0:3000".into());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address, "filmquiz listening");
    axum::serve(listener, routes::router(state, &frontend))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
