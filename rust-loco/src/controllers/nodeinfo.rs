//! NodeInfo controller

use axum::Json;
use loco_rs::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct Software {
    pub name: String,
    pub version: String,
}

#[derive(Serialize)]
pub struct NodeInfoResponse {
    pub version: String,
    pub software: Software,
    pub protocols: Vec<String>,
    #[serde(rename = "openRegistrations")]
    pub open_registrations: bool,
}

/// GET /nodeinfo
pub async fn nodeinfo() -> Json<NodeInfoResponse> {
    Json(NodeInfoResponse {
        version: "2.1".to_string(),
        software: Software {
            name: "xq-loco".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
        protocols: vec!["xq".to_string(), "activitypub".to_string()],
        open_registrations: false,
    })
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/")
        .add("/nodeinfo", get(nodeinfo))
}
