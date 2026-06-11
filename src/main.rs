mod config;
mod db;
mod errors;
mod handlers;
mod models;

use std::net::SocketAddr;

use axum::extract::Request;
use axum::http::header::AUTHORIZATION;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber;

use config::Config;
use errors::AppError;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_file("config.toml")
        .expect("Failed to load config.toml");

    let pool = db::create_pool(&config.database)
        .await
        .expect("Failed to connect to database");

    db::run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    let auth_username = config.auth.username.clone();
    let auth_password = config.auth.password.clone();

    let app = Router::new()
        .route("/", get(root).post(root))
        .route("/pub", post(handlers::pub_handler::handle_pub))
        .route("/locations", get(handlers::query_handler::handle_locations))
        .route("/latest", get(handlers::query_handler::handle_latest))
        .route("/health", get(health))
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn(move |req: Request, next: Next| {
            let username = auth_username.clone();
            let password = auth_password.clone();
            async move { auth_middleware(req, next, &username, &password).await }
        }))
        .layer(CorsLayer::permissive())
        .with_state(pool);

    let addr: SocketAddr = format!("{}:{}", config.server.host, config.server.port)
        .parse()
        .expect("Invalid server address");

    tracing::info!("Server starting on {}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn auth_middleware(
    req: Request,
    next: Next,
    expected_user: &str,
    expected_pass: &str,
) -> Result<Response, AppError> {
    let path = req.uri().path();
    if path == "/health" || path == "/" {
        return Ok(next.run(req).await);
    }

    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Basic "))
        .and_then(|v| base64_decode(v))
        .and_then(|decoded| {
            let mut parts = decoded.splitn(2, ':');
            let user = parts.next()?;
            let pass = parts.next()?;
            Some((user.to_string(), pass.to_string()))
        });

    match auth_header {
        Some((user, pass)) if user == expected_user && pass == expected_pass => {
            Ok(next.run(req).await)
        }
        _ => Err(AppError::Unauthorized),
    }
}

fn base64_decode(encoded: &str) -> Option<String> {
    use base64::Engine;
    let engine = base64::engine::general_purpose::STANDARD;
    let bytes = engine.decode(encoded.as_bytes()).ok()?;
    String::from_utf8(bytes).ok()
}

async fn root() -> Json<serde_json::Value> {
    Json(json!({"status": "ok"}))
}

async fn health() -> Json<serde_json::Value> {
    Json(json!({"status": "ok"}))
}
