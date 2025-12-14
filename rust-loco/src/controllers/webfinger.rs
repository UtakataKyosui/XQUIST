//! WebFinger controller

use axum::{extract::Query, http::StatusCode, Json};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct WebFingerQuery {
    pub resource: String,
}

#[derive(Serialize)]
pub struct WebFingerLink {
    pub rel: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub link_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

#[derive(Serialize)]
pub struct WebFingerResponse {
    pub subject: String,
    pub aliases: Vec<String>,
    pub links: Vec<WebFingerLink>,
}

/// GET /.well-known/webfinger
pub async fn webfinger(
    Query(query): Query<WebFingerQuery>,
) -> Result<Json<WebFingerResponse>, StatusCode> {
    let resource = query.resource.strip_prefix("acct:").unwrap_or(&query.resource);
    let parts: Vec<&str> = resource.split('@').collect();
    
    if parts.len() != 2 {
        return Err(StatusCode::BAD_REQUEST);
    }
    
    let username = parts[0];
    let domain = parts[1];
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

pub fn routes() -> Routes {
    Routes::new()
        .prefix("/.well-known")
        .add("/webfinger", get(webfinger))
}
