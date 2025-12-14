//! Actor controller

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
pub struct PublicKey {
    pub id: String,
    pub owner: String,
    #[serde(rename = "publicKeyPem")]
    pub public_key_pem: String,
}

#[derive(Serialize)]
pub struct ActorResponse {
    #[serde(rename = "@context")]
    pub context: Vec<String>,
    pub id: String,
    #[serde(rename = "type")]
    pub actor_type: String,
    #[serde(rename = "preferredUsername")]
    pub preferred_username: String,
    pub name: String,
    pub summary: String,
    pub inbox: String,
    pub outbox: String,
    pub followers: String,
    pub following: String,
    #[serde(rename = "publicKey")]
    pub public_key: PublicKey,
}

/// GET /users/:username
pub async fn show(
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
        // Return Protocol Buffer format
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/x-xq")],
            Bytes::from("Binary protobuf data would be here"),
        ).into_response()
    } else {
        let actor = ActorResponse {
            context: vec![
                "https://www.w3.org/ns/activitystreams".to_string(),
                "https://w3id.org/security/v1".to_string(),
            ],
            id: actor_id.clone(),
            actor_type: "Person".to_string(),
            preferred_username: username.clone(),
            name: format!("User {}", username),
            summary: "A sample XQ user".to_string(),
            inbox: format!("{}/inbox", actor_id),
            outbox: format!("{}/outbox", actor_id),
            followers: format!("{}/followers", actor_id),
            following: format!("{}/following", actor_id),
            public_key: PublicKey {
                id: format!("{}#main-key", actor_id),
                owner: actor_id,
                public_key_pem: "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----".to_string(),
            },
        };
        
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/activity+json")],
            Json(actor),
        ).into_response()
    }
}

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/users")
        .add("/:username", get(show))
}
