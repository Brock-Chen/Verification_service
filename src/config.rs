use actix_web::web;

use crate::routes::{ login, third_party_login };

pub fn third_party_login(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/third_party/login")
        .service(third_party_login::google_auth)
        .service(third_party_login::google_redirect)
    );
}

pub fn login(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/login")
        .service(login::register)
        .service(login::login)
        .service(login::email_verify_code)
        .service(login::forget_password)
        .service(login::reset_password)
    );
}