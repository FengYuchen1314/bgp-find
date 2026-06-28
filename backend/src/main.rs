mod config;
mod error;
mod routes;
mod services;
mod validation;

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};
use config::Config;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub struct AppState {
    pub config: Config,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "bgp_find_backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let state = Arc::new(AppState {
        config: config.clone(),
    });

    let api = Router::new()
        .route("/health", get(routes::health))
        .route("/ping", post(routes::ping_handler))
        .route("/ping/stream", post(routes::ping_stream_handler))
        .route("/tcping", post(routes::tcping_handler))
        .route("/tcping/stream", post(routes::tcping_stream_handler))
        .route("/speed", post(routes::speed_handler))
        .route("/speed/stream", post(routes::speed_stream_handler))
        .route("/bgp/info", get(routes::bgp_info_handler))
        .route("/bgp/route", get(routes::bgp_route_handler))
        .with_state(state);

    let mut app = Router::new().nest("/api", api).layer(
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any),
    );

    if let Some(static_dir) = &config.static_dir {
        let index = format!("{static_dir}/index.html");
        app = app.fallback_service(
            ServeDir::new(static_dir).not_found_service(ServeFile::new(index)),
        );
    }

    let app = app.layer(TraceLayer::new_for_http());

    tracing::info!("listening on {}", config.bind_addr);
    let listener = tokio::net::TcpListener::bind(&config.bind_addr)
        .await
        .expect("bind failed");
    axum::serve(listener, app).await.expect("server failed");
}
