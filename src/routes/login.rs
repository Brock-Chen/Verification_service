use actix_web::{ post, put, web, HttpResponse, Responder };
use serde::{ Deserialize, Serialize };
use serde_json::Value;
use argon2::{ self, Config };
use rand_core::{ RngCore, OsRng };
use chat_auth_service::{ models::NewAccount, sql::account };
use redis::aio::MultiplexedConnection;
use std::sync::Arc;

use crate::redis::RedisConn;
use crate::auth::{ jwt::encode_jwt, send_grid_config::{ email_verify, generate_verification_code } };

#[derive(Deserialize, Serialize, Debug)]
struct ReqNewAccount {
    username: String,
    email: String,
    password: String
}
#[derive(Deserialize)]
struct Login {
    email: String,
    password: String
}
#[derive(Deserialize)]
struct ResetPassword {
    email: String,
    password: String,
    code: u32
}

fn hash_password(password: String) -> String {
    let mut salt = [0u8; 16]; 
    OsRng.fill_bytes(&mut salt);
    let config = Config::default();
    return argon2::hash_encoded(password.as_bytes(), &salt, &config).unwrap_or(String::new());
}


#[post("/register")]
pub async fn register(conn_redis: web::Data<Arc<MultiplexedConnection>>, account_info: web::Json<ReqNewAccount>) -> impl Responder {
    let info = account_info.into_inner();
    let ReqNewAccount { username, email, password } = info;
    let hashed_password = hash_password(password);

    if hashed_password != String::new() {
        let result = account::create_account(NewAccount { username: username.clone(), email: email.clone(), hashed_password });
        match result.data {
            Ok(user_id) => {
                let verification_code = generate_verification_code();
                RedisConn::set_email_code(conn_redis, email.clone(), verification_code).await;
                let email_verification = email_verify(verification_code, email, username).await;
                if let Err(e) = email_verification {
                    return HttpResponse::InternalServerError().body(format!("email verify is error, error: {}", e))
                }
                return HttpResponse::Ok().body(format!("Your user_id is {user_id}"))
            },
            Err(e) => return HttpResponse::BadRequest().body(e)
        };
    }
    HttpResponse::InternalServerError().body("hash password is error")
}

#[post("/login")]
pub async fn login(conn_redis: web::Data<Arc<MultiplexedConnection>>, req: web::Json<Login>) -> impl Responder {
    let req_data = req.into_inner();
    let account_info = account::get_account(req_data.email);
    let (hashed_password, id, email, username, verified);

    match account_info.data {
        Ok(val) => {
            hashed_password = val.hashed_password;
            id = val.id;
            email = val.email;
            username = val.username;
            verified = val.verified;
        },
        Err(e) => if account_info.error == 1 {
            return HttpResponse::BadRequest().body(e)
        } else {
            return HttpResponse::InternalServerError().body(e)
        }
    }

    let valid = argon2::verify_encoded(&hashed_password, req_data.password.as_bytes());
    match valid {
        Ok(true) => {
            let token = encode_jwt(email.clone(), id);
            match token {
                Ok(s) => {
                    if !verified {
                        let verification_code = generate_verification_code();
                        RedisConn::set_email_code(conn_redis, email.clone(), verification_code).await;
                        let email_verification = email_verify(verification_code, email, username).await;
                        if let Err(e) = email_verification {
                            return HttpResponse::BadGateway().body(format!("email verify is error, error: {}", e))
                        }
                        return HttpResponse::Unauthorized().body("Please verify your email address");
                    }
                    HttpResponse::Ok().body(format!("sucess login! The jwt token is {}", s))
                },
                Err(e) => HttpResponse::BadRequest().body(format!("{e}"))
            }
        },
        Ok(false) => HttpResponse::BadRequest().body("Email or password error!"),
        Err(e) => HttpResponse::BadRequest().body(format!("{e}"))
    }
}

#[post("/email_verify")]
pub async fn email_verify_code(conn_redis: web::Data<Arc<MultiplexedConnection>>, req: web::Json<Value>) -> impl Responder {
    let json_data = req.into_inner();
    let Some(email) = json_data.get("email") else {
        return HttpResponse::BadRequest().body("Param is not found, email is empty")
    };
    let email = email.as_str().unwrap_or("").to_string();
    
    if let Some(code) = json_data.get("code") {
        let verify_code = RedisConn::get_email_code(conn_redis, email.clone()).await;
        if code == verify_code {
            let result = account::email_verification(email);
            if result.error != 0 {
                return HttpResponse::InternalServerError().body("Server is error")
            };
            return HttpResponse::Ok().body("Verification successful")
        } else if verify_code == 1 {
            return HttpResponse::BadRequest().body("Email Verification Letter is expired")
        } else if verify_code == 0 {
            return HttpResponse::InternalServerError().body("Redis server is error")
        } else if code != verify_code {
            return HttpResponse::BadRequest().body("Code is not correct")
        }
    }
    
    HttpResponse::BadRequest().body("Param is not found, code is empty")
}

#[post("/forgot_password")]
pub async fn forget_password(conn_redis: web::Data<Arc<MultiplexedConnection>>, req: web::Json<Value>) -> impl Responder {
    let json_data = req.into_inner();
    let Some(email) = json_data.get("email") else {
        return HttpResponse::BadRequest().body("Param is not found, email is empty")
    };
    let email = email.as_str().unwrap_or("").to_string() + "_forgot_password";

    let verification_code = generate_verification_code();
    RedisConn::set_email_code(conn_redis, email.clone(), verification_code).await;
    let email_verification = email_verify(verification_code, email, String::from("Dear user")).await;
    if let Err(e) = email_verification {
        return HttpResponse::BadGateway().body(format!("email verify is error, error: {}", e))
    }

    HttpResponse::Ok().body("send code to email successful")
}

#[put("/reset_password")]
pub async fn reset_password(conn_redis: web::Data<Arc<MultiplexedConnection>>, req: web::Json<ResetPassword>) -> impl Responder {
    let req_data = req.into_inner();
    let ResetPassword { email, password, code } = req_data;
    let verify_code = RedisConn::get_email_code(conn_redis, email.clone() + "_forgot_password").await;

    if code == verify_code {
        let hashed_password = hash_password(password);
        let reset_password_result = account::reset_password(email, hashed_password);
        if let Err(e) = reset_password_result.data {
            return HttpResponse::InternalServerError().body(e)
        }
        match reset_password_result.error {
            99 => return HttpResponse::BadRequest().body("The new password must not be the same as the old password"),
            1 => return HttpResponse::BadRequest().body("The email is not found"),
            _ => ()
        }
    } else {
        return HttpResponse::BadRequest().body("Email Verification Letter is expired")
    }

    HttpResponse::Ok().body("reset password is successful")
}