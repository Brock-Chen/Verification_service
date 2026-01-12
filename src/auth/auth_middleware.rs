use actix_web::{ body::BoxBody, dev::{ ServiceRequest, ServiceResponse }, http, Error, error };
use actix_web::middleware::Next;

use super::jwt::decode_jwt;

pub async fn check_auth_middleware(
    req: ServiceRequest,
    next: Next<BoxBody>,
) -> Result<ServiceResponse<BoxBody>, Error> {
    let path = req.path();

    // 匹配單個路徑前墜部分
    if path.starts_with("/login") {
        return next.call(req).await;
    }
    if path.starts_with("/third_party/login") {
        return next.call(req).await;
    }

    // 當需要匹配多個具體路徑時
    use std::collections::HashSet;
    let allowed_paths: HashSet<&str> = ["/", "/ws/"].into_iter().collect();
    if allowed_paths.contains(path) {
        return next.call(req).await;
    }
    
    let auth = req.headers().get(http::header::AUTHORIZATION);
    let token: String;
    match auth {
        Some(auth) => {
            if let Ok(auth_str) = auth.to_str() {
                token = auth_str.trim_start_matches("Bearer ").to_owned();
            }
            else {
                return Err(error::ErrorBadRequest("Authorization header is error"));
            }
        },
        None => return Err(error::ErrorBadRequest("Missing Authorization header"))
    }
    
    let claim = decode_jwt(token);
    match claim {
        Ok(_claim) => Ok(next.call(req).await?),
        Err(e) => {
            println!("JWT decode error: {}", e);
            Err(error::ErrorUnauthorized(format!("JWT decode error: {}", e)))
        }
    }
}