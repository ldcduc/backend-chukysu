mod config;
mod handlers;
mod models;
mod routes;

use actix_web::{App, HttpResponse, HttpServer, Result, middleware::Logger, web};
use serde_json::json;

async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "service": "backend-chukysu",
        "status": "healthy",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION")
    })))
}

async fn welcome() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "message": "Welcome to Chukysu Backend API",
        "version": env!("CARGO_PKG_VERSION")
    })))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    let host = "127.0.0.1";
    let port = 8080;

    println!("🚀 Starting Chukysu Backend Server");
    println!("📍 Server running at http://{}:{}", host, port);
    println!("🏥 Health check: http://{}:{}/health", host, port);

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default())
            .route("/", web::get().to(welcome))
            .route("/health", web::get().to(health_check))
            .configure(routes::configure_routes)
    })
    .bind(format!("{}:{}", host, port))?
    .run()
    .await
}
