//! Inbox controller

use axum::{
    body::Bytes,
    extract::Path,
    http::{header, HeaderMap, StatusCode},
};
use loco_rs::prelude::*;

/// POST /users/:username/inbox
pub async fn create(
    Path(username): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    
    tracing::info!(
        "Received activity for {} (content-type: {})",
        username,
        content_type
    );
    
    if content_type.contains("application/x-xq") {
        tracing::info!("XQ binary data received: {} bytes", body.len());
        // In real implementation: decode protobuf, verify signature, process
    } else {
        tracing::info!("JSON-LD activity received");
        // In real implementation: parse JSON-LD, process
    }
    
    StatusCode::ACCEPTED
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/users")
        .add("/:username/inbox", post(create))
}
