//! Inbox endpoint for receiving activities

use axum::{
    extract::Path,
    http::{header, StatusCode, HeaderMap},
    body::Bytes,
    response::IntoResponse,
};
use prost::Message;

use crate::proto::xq::{Activity, ActivityType};

/// POST /users/:username/inbox
/// 
/// Receives incoming activities from other servers
pub async fn inbox(
    Path(username): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> impl IntoResponse {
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
        // Parse XQ Protocol Buffer
        match Activity::decode(body) {
            Ok(activity) => {
                let activity_type = ActivityType::try_from(activity.r#type)
                    .unwrap_or(ActivityType::Unspecified);
                
                tracing::info!(
                    "XQ Activity received: {:?} from {}",
                    activity_type,
                    activity.actor
                );
                
                // Process activity based on type
                match activity_type {
                    ActivityType::Follow => {
                        tracing::info!("Follow request from {}", activity.actor);
                        // In real implementation: verify signature, create follow relationship
                    }
                    ActivityType::Create => {
                        tracing::info!("Create activity from {}", activity.actor);
                        // In real implementation: store the created object
                    }
                    ActivityType::Like => {
                        tracing::info!("Like from {}", activity.actor);
                    }
                    ActivityType::Announce => {
                        tracing::info!("Boost from {}", activity.actor);
                    }
                    _ => {
                        tracing::debug!("Unhandled activity type: {:?}", activity_type);
                    }
                }
                
                StatusCode::ACCEPTED
            }
            Err(e) => {
                tracing::error!("Failed to decode XQ activity: {}", e);
                StatusCode::BAD_REQUEST
            }
        }
    } else {
        // For JSON-LD/ActivityPub format
        tracing::info!("Received JSON-LD activity (not fully implemented)");
        
        // In a full implementation, parse JSON-LD and convert to internal format
        StatusCode::ACCEPTED
    }
}
