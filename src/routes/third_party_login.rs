use actix_web::{ get, web, HttpResponse, Responder };
use serde::Deserialize;
use tracing::error;
use openidconnect::{
    core::{ CoreClient, CoreResponseType }, reqwest::async_http_client,
    AuthenticationFlow, AuthorizationRequest, AuthorizationCode, CsrfToken, Scope, Nonce,
    OAuth2TokenResponse, TokenResponse
};
use actix_session::Session;
use redis::aio::MultiplexedConnection;
use std::sync::Arc;

use chat_auth_service::{ models::NewAccount, sql::account };
use crate::auth::jwt::encode_jwt;
use crate::redis::RedisConn;


#[derive(Deserialize)]
struct AuthQuery {
    code: String,
    state: String,
}

#[get("/auth/google")]
pub async fn google_auth(client: web::Data<CoreClient>, session: Session, conn_redis: web::Data<Arc<MultiplexedConnection>>) -> impl Responder {
    let auth_request: AuthorizationRequest<_, _, _> = {
        client
            .authorize_url(
                AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
                || CsrfToken::new_random(),
                || Nonce::new_random(),
            )
            .add_scope(Scope::new("openid".to_string()))
            .add_scope(Scope::new("profile".to_string()))
            .add_scope(Scope::new("email".to_string()))
    };

    let (url, csrf_token, nonce) = auth_request.url();
    if let Err(e) = session.insert("oauth_state", &csrf_token) {
        return HttpResponse::InternalServerError().body(e.to_string());
    }
    RedisConn::set_nonce(conn_redis, csrf_token.secret().to_string(), nonce.secret().to_string()).await;

    HttpResponse::Found()
        .append_header(("Location", url.to_string()))
        .finish()
}

#[get("/auth/google/redirect")]
pub async fn google_redirect(
    query: web::Query<AuthQuery>,
    session: Session,
    client: web::Data<CoreClient>,
    conn_redis: web::Data<Arc<MultiplexedConnection>>
) -> impl Responder {
    let auth_code = AuthorizationCode::new(query.code.clone());
    let state_received = CsrfToken::new(query.state.clone());

    let saved_state: Option<String> = session.get("oauth_state").unwrap_or(None);
    match saved_state {
        Some(ref s) if s == state_received.secret() => {
            session.remove("oauth_state");
        },
        _ => {
            // state 不符或 Session 消失，疑似 CSRF 攻擊
            error!("CSRF error");
            return HttpResponse::Forbidden().body("CSRF 驗證失敗：請求來源不明")
        }
    }

    // 使用授權碼換取 access token 和 ID token
    let token_response = client
        .exchange_code(auth_code)
        .request_async(async_http_client)
        .await
        .map_err(|err| {
            eprintln!("Failed to exchange code for token: {:?}", err);
            return actix_web::error::ErrorInternalServerError("OAuth token exchange failed")
        });

    let mut jwt_token = String::new();
    match token_response {
        Ok(token) => {
            let _access_token = token.access_token().secret().clone();
            let id_token = if let Some(id_token) = token.id_token() {
                id_token
            } else {
                return HttpResponse::BadRequest().body("No ID token received")
            };

            let nonce = RedisConn::get_nonce(conn_redis, state_received.secret().clone()).await;
            if nonce == 0 {
                return HttpResponse::InternalServerError().body("")
            } else if nonce == 1 {
                return HttpResponse::BadRequest().body("nonce is expire")
            }
            let id_token_claims = id_token
                .claims(&client.id_token_verifier(), &Nonce::new(nonce.to_string()));

            match id_token_claims {
                Ok(id_token) => {
                    let email = id_token.email().map(|e| e.as_str()).unwrap_or("no-email");
                    let name = id_token.name().and_then(|n| n.get(None).map(|s| s.as_str())).unwrap_or("no-name");

                    let new_account = NewAccount { username: name.to_string(), email: email.to_string(), hashed_password: String::from("OAUTH_USER_NO_PASSWORD") };
                    match account::create_account(new_account).data {
                        Ok(user_id) => {
                            let encode_result = encode_jwt(email.to_string(), user_id.parse::<i64>().unwrap());
                            if let Ok(token) = encode_result { jwt_token = token }
                        },
                        Err(e) => return HttpResponse::BadRequest().body(e)
                    }

                },
                Err(e) => return HttpResponse::BadRequest().body(format!("Failed to verify ID token: {e}"))
            };

        },
        Err(e) => return HttpResponse::BadGateway().body(format!("{e}"))
    }

    HttpResponse::Found()
        .append_header(("Location", format!("http://localhost:3000/?token={}", jwt_token)))
        .finish()
}