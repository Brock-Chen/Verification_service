use reqwest::header::{ HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE };
use serde::Serialize;
use rand::{ Rng, thread_rng };
use std::env;

#[derive(Serialize)]
struct Personalization {
    to: Vec<EmailAddress>,
    dynamic_template_data: serde_json::Value,
}

#[derive(Serialize)]
struct EmailAddress {
    email: String,
    name: Option<String>,
}

#[derive(Serialize)]
struct SendGridEmail {
    personalizations: Vec<Personalization>,
    from: EmailAddress,
    template_id: String,
}

pub fn generate_verification_code() -> u32 {
    thread_rng().gen_range(100_000..=999_999)
}

pub async fn email_verify(code: u32, email: String, username: String) -> Result<(), Box<dyn std::error::Error>> {
    // 準備 API 請求的 JSON 數據
    let request_body = SendGridEmail {
        personalizations: vec![
            Personalization {
                to: vec![EmailAddress { email, name: Some(username.clone()) }],
                dynamic_template_data: serde_json::json!({
                    "name": username,
                    "verification_code": code.to_string(),
                }),
            }
        ],
        from: EmailAddress { email: "donothingchat@gmail.com".to_string(), name: None },
        template_id: env::var("TEMPLATE_ID").expect("Missing TEMPLATE_ID").to_string(),
    };

    let client = reqwest::Client::new();
    let mut headers = HeaderMap::new();
    headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", env::var("SENDGRID_API_KEY").expect("Missing SENDGRID_API_KEY")))?);
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    // 發送 API 請求
    let response = client
        .post("https://api.sendgrid.com/v3/mail/send")
        .headers(headers)
        .json(&request_body)
        .send()
        .await?;

    println!("API 請求狀態: {}", response.status());

    Ok(())
}