//! XQ Protocol - Axum Implementation
//! 
//! This is a sample implementation of the XQ protocol using Axum.

use axum::{
    Router,
    routing::{get, post},
    http::StatusCode,
};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod handlers;
mod proto;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "xq_axum=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Build router
    let app = Router::new()
        .route("/health", get(handlers::health::health_check))
        .route("/nodeinfo", get(handlers::nodeinfo::node_info))
        .route("/.well-known/webfinger", get(handlers::webfinger::webfinger))
        .route("/users/:username", get(handlers::actor::get_actor))
        .route("/users/:username/inbox", post(handlers::inbox::inbox))
        .route("/users/:username/outbox", get(handlers::outbox::get_outbox))
        .layer(TraceLayer::new_for_http());

    // Run server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("🚀 XQ Axum server running on http://0.0.0.0:3000");
    
    axum::serve(listener, app).await.unwrap();
}
