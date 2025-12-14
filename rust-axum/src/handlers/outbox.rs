//! Outbox endpoint for listing user activities

use axum::{
    extract::Path,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use bytes::Bytes;
use prost::Message;
use serde::Serialize;

use crate::proto::xq::{ActivityCollection, Activity, ActivityType, Object, ObjectType};

/// JSON representation of ActivityCollection
#[derive(Serialize)]
pub struct ActivityCollectionJson {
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
/// 
/// Returns the user's outbox (list of activities they've performed)
pub async fn get_outbox(
    Path(username): Path<String>,
    headers: HeaderMap,
) -> Response {
    let base_url = "https://example.com";
    let actor_id = format!("{}/users/{}", base_url, username);
    
    // Create sample activities
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    
    let sample_note = Object {
        id: format!("{}/notes/1", actor_id),
        r#type: ObjectType::Note as i32,
        content: "<p>Hello from XQ!</p>".to_string(),
        attributed_to: actor_id.clone(),
        published: now,
        ..Default::default()
    };
    
    let sample_activity = Activity {
        id: format!("{}/activities/1", actor_id),
        r#type: ActivityType::Create as i32,
        actor: actor_id.clone(),
        target: Some(crate::proto::xq::activity::Target::Object(sample_note)),
        published: now,
        to: vec!["https://www.w3.org/ns/activitystreams#Public".to_string()],
        ..Default::default()
    };
    
    let collection = ActivityCollection {
        id: format!("{}/outbox", actor_id),
        total_items: 1,
        items: vec![sample_activity],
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
        collection.encode(&mut buf).unwrap();
        
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/x-xq")],
            Bytes::from(buf),
        ).into_response()
    } else {
        // Return JSON-LD format
        let json = ActivityCollectionJson {
            context: "https://www.w3.org/ns/activitystreams".to_string(),
            id: collection.id,
            collection_type: "OrderedCollection".to_string(),
            total_items: collection.total_items,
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
            Json(json),
        ).into_response()
    }
}
