//! Outbox controller

use axum::{
    extract::Path,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use bytes::Bytes;
use loco_rs::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct OutboxCollection {
    #[serde(rename = "@context")]
    pub context: String,
    pub id: String,
    #[serde(rename = "type")]
    pub collection_type: String,
    #[serde(rename = "totalItems")]
    pub total_items: i64,
    #[serde(rename = "orderedItems")]
    pub ordered_items: Vec<serde_json::Value>,
}

/// GET /users/:username/outbox
pub async fn index(
    Path(username): Path<String>,
    headers: HeaderMap,
) -> Response {
    let base_url = "https://example.com";
    let actor_id = format!("{}/users/{}", base_url, username);
    
    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/activity+json");
    
    if accept.contains("application/x-xq") {
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/x-xq")],
            Bytes::from("Binary protobuf data would be here"),
        ).into_response()
    } else {
        let collection = OutboxCollection {
            context: "https://www.w3.org/ns/activitystreams".to_string(),
            id: format!("{}/outbox", actor_id),
            collection_type: "OrderedCollection".to_string(),
            total_items: 1,
            ordered_items: vec![
                serde_json::json!({
                    "@context": "https://www.w3.org/ns/activitystreams",
                    "id": format!("{}/activities/1", actor_id),
                    "type": "Create",
                    "actor": actor_id,
                    "object": {
                        "id": format!("{}/notes/1", actor_id),
                        "type": "Note",
                        "content": "<p>Hello from XQ!</p>",
                        "attributedTo": actor_id,
                    },
                    "to": ["https://www.w3.org/ns/activitystreams#Public"]
                })
            ],
        };
        
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/activity+json")],
            Json(collection),
        ).into_response()
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/users")
        .add("/:username/outbox", get(index))
}
