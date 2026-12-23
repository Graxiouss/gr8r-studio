use axum::{http::StatusCode, response::IntoResponse, routing::get, Router};
use std::{env, net::SocketAddr, path::PathBuf};
use tower_http::services::{ServeDir, ServeFile};

async fn health() -> &'static str {
    "ok"
}

async fn spa_fallback() -> impl IntoResponse {
    let index = PathBuf::from("dist/index.html");
    match std::fs::read_to_string(index) {
        Ok(html) => (StatusCode::OK, html).into_response(),
        Err(_) => (
            StatusCode::NOT_FOUND,
            "Frontend build not found. Run `trunk build --release` first.",
        )
            .into_response(),
    }
}

#[tokio::main]
async fn main() {
    let dist = env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("dist");
    let app = Router::new()
        .route("/api/health", get(health))
        .fallback_service(ServeDir::new(&dist).fallback(ServeFile::new(dist.join("index.html"))))
        .fallback(spa_fallback);
    let port = env::var("PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8080);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Gr8r Studio Rust SPA listening on http://0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
