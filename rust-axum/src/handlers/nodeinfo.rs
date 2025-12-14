//! NodeInfo endpoint for server discovery

use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct NodeInfo {
    pub version: String,
    pub software: Software,
    pub protocols: Vec<String>,
    pub open_registrations: bool,
}

#[derive(Serialize)]
pub struct Software {
    pub name: String,
    pub version: String,
}

/// GET /nodeinfo
/// 
/// Returns NodeInfo 2.1 compatible response
pub async fn node_info() -> Json<NodeInfo> {
    Json(NodeInfo {
        version: "2.1".to_string(),
        software: Software {
            name: "xq-axum".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
        protocols: vec!["xq".to_string(), "activitypub".to_string()],
        open_registrations: false,
    })
}
