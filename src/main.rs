use actix_web::{ get, http, App, HttpResponse, HttpServer, Responder, middleware::from_fn, cookie::Key };
use actix_cors::Cors;
use tracing_subscriber::{ fmt::format::FmtSpan, EnvFilter };
use dotenvy::dotenv;
use actix_session::{ SessionMiddleware, storage::CookieSessionStore };
use chat_auth_service::redis_initialization;

mod config;
mod routes;
mod auth;
mod redis;


#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello, World!")
}



#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info"))
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
        .with_writer(std::fs::File::create("tracing.log").unwrap())
        .init();

    dotenv().ok();
    let secret_key = Key::generate();

    let google_client = auth::third_party_login_init::init_google_client().await;
    let redis_client  = redis_initialization()
        .await
        .expect("Fatal: Could not initialize Redis connection");

    HttpServer::new(move || {
        App::new()
        .app_data(google_client.clone())
        .app_data(redis_client.clone())
        .wrap(from_fn(auth::auth_middleware::check_auth_middleware))
        .wrap(
            SessionMiddleware::builder(
                CookieSessionStore::default(), 
                secret_key.clone()
            )
            .cookie_name("auth-session".to_string())
            .cookie_secure(false) // dev
            .build()
        )
        .wrap(
            Cors::default()
                .allowed_origin("http://localhost:3000")
                .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
                .allowed_headers(vec![http::header::AUTHORIZATION, http::header::ACCEPT, http::header::CONTENT_TYPE])
                .max_age(3600),
        )
        .service(hello)
        .configure(config::login)
        .configure(config::third_party_login)
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}