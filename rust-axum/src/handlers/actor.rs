//! Actor endpoints

use axum::{
    extract::Path,
    http::{header, StatusCode, HeaderMap},
    response::{IntoResponse, Response},
    Json,
};
use bytes::Bytes;
use prost::Message;
use serde::Serialize;

use crate::proto::xq::{Actor, ActorType, PublicKey};

/// JSON representation of an Actor (for ActivityPub compatibility)
#[derive(Serialize)]
pub struct ActorJson {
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
    pub public_key: PublicKeyJson,
}

#[derive(Serialize)]
pub struct PublicKeyJson {
    pub id: String,
    pub owner: String,
    #[serde(rename = "publicKeyPem")]
    pub public_key_pem: String,
}

/// GET /users/:username
/// 
/// Returns actor information in either XQ (protobuf) or ActivityPub (JSON) format
/// based on Accept header content negotiation
pub async fn get_actor(
    Path(username): Path<String>,
    headers: HeaderMap,
) -> Response {
    // Create sample actor
    let base_url = "https://example.com";
    let actor_id = format!("{}/users/{}", base_url, username);
    
    let actor = Actor {
        id: actor_id.clone(),
        r#type: ActorType::Person as i32,
        preferred_username: username.clone(),
        name: format!("User {}", username),
        summary: "A sample XQ user".to_string(),
        inbox: format!("{}/inbox", actor_id),
        outbox: format!("{}/outbox", actor_id),
        followers: format!("{}/followers", actor_id),
        following: format!("{}/following", actor_id),
        public_key: Some(PublicKey {
            id: format!("{}#main-key", actor_id),
            owner: actor_id.clone(),
            public_key_pem: "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----".to_string(),
        }),
        ..Default::default()
    };
    
    // Content negotiation
    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/activity+json");
    
    if accept.contains("application/x-xq") {
        // Return Protocol Buffer format
        let mut buf = Vec::new();
        actor.encode(&mut buf).unwrap();
        
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/x-xq")],
            Bytes::from(buf),
        ).into_response()
    } else {
        // Return JSON-LD format (ActivityPub compatible)
        let json = ActorJson {
            context: vec![
                "https://www.w3.org/ns/activitystreams".to_string(),
                "https://w3id.org/security/v1".to_string(),
            ],
            id: actor.id.clone(),
            actor_type: "Person".to_string(),
            preferred_username: actor.preferred_username,
            name: actor.name,
            summary: actor.summary,
            inbox: actor.inbox,
            outbox: actor.outbox,
            followers: actor.followers,
            following: actor.following,
            public_key: PublicKeyJson {
                id: actor.public_key.as_ref().map(|k| k.id.clone()).unwrap_or_default(),
                owner: actor.public_key.as_ref().map(|k| k.owner.clone()).unwrap_or_default(),
                public_key_pem: actor.public_key.as_ref().map(|k| k.public_key_pem.clone()).unwrap_or_default(),
            },
        };
        
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/activity+json")],
            Json(json),
        ).into_response()
    }
}
