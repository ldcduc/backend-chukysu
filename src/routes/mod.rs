use actix_web::web;

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/api/v1").route("/status", web::get().to(crate::handlers::get_status)));
}
