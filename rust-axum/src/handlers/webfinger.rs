//! WebFinger endpoint for user discovery

use axum::{
    extract::Query,
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct WebFingerQuery {
    pub resource: String,
}

#[derive(Serialize)]
pub struct WebFingerResponse {
    pub subject: String,
    pub aliases: Vec<String>,
    pub links: Vec<WebFingerLink>,
}

#[derive(Serialize)]
pub struct WebFingerLink {
    pub rel: String,
    #[serde(rename = "type")]
    pub link_type: Option<String>,
    pub href: Option<String>,
}

/// GET /.well-known/webfinger
/// 
/// WebFinger endpoint for user discovery
pub async fn webfinger(
    Query(query): Query<WebFingerQuery>,
) -> Result<Json<WebFingerResponse>, StatusCode> {
    // Parse acct:user@domain format
    let resource = query.resource.strip_prefix("acct:").unwrap_or(&query.resource);
    
    let parts: Vec<&str> = resource.split('@').collect();
    if parts.len() != 2 {
        return Err(StatusCode::BAD_REQUEST);
    }
    
    let username = parts[0];
    let domain = parts[1];
    
    // In a real implementation, look up user from database
    let actor_url = format!("https://{}/users/{}", domain, username);
    
    Ok(Json(WebFingerResponse {
        subject: format!("acct:{}@{}", username, domain),
        aliases: vec![actor_url.clone()],
        links: vec![
            WebFingerLink {
                rel: "self".to_string(),
                link_type: Some("application/activity+json".to_string()),
                href: Some(actor_url.clone()),
            },
            WebFingerLink {
                rel: "self".to_string(),
                link_type: Some("application/x-xq".to_string()),
                href: Some(actor_url),
            },
        ],
    }))
}
