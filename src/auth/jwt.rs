use chrono:: { Duration , Utc };
use serde::{ Deserialize, Serialize };
use jsonwebtoken::{ decode, encode, DecodingKey, EncodingKey, Header, TokenData, Validation, errors::Error };
use std::env;

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub exp: usize,
    pub iat: usize,
    pub email: String,
    pub id: i64,
}

pub fn encode_jwt(email: String, id: i64) -> Result<String, Error> {
    let now = Utc::now();
    let expire = Duration::days(30);
    let claims = Claims {
        exp: (now + expire).timestamp() as usize,
        iat: now.timestamp() as usize,
        email,
        id,
    };

    let secret = env::var("JWT_SECRET").expect("JWT_SECRET is not found");

    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_ref()))
}

pub fn decode_jwt(jwt: String) -> Result<TokenData<Claims>, Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET is not found");

    let claim_data: Result<TokenData<Claims>, Error> = decode(
        &jwt,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::default(),
    );
    claim_data
}