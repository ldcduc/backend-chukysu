use actix_web::{HttpResponse, Result};
use serde_json::json;

pub async fn get_status() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "api_version": "v1",
        "service": "backend-chukysu",
        "status": "operational",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}
