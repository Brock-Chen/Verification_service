use actix_web::web;
use openidconnect::{
    core::{ CoreClient, CoreProviderMetadata },
    reqwest::async_http_client,
    ClientId, ClientSecret, IssuerUrl, RedirectUrl,
};
use std::env;

pub async fn init_google_client() -> web::Data<CoreClient> {
    let google_issuer_url = IssuerUrl::new("https://accounts.google.com".to_string())
        .expect("Invalid URL");

    let provider_metadata = CoreProviderMetadata::discover_async(google_issuer_url, async_http_client)
        .await
        .expect("Failed to discover OpenID metadata");

    let base_url = env::var("BASE_URL").expect("BASE_URL missing");
    let client = CoreClient::from_provider_metadata(
        provider_metadata,
        ClientId::new(env::var("GOOGLE_CLIENT_ID").expect("Missing GOOGLE_CLIENT_ID")),
        Some(ClientSecret::new(env::var("GOOGLE_CLIENT_SECRET").expect("Missing GOOGLE_CLIENT_SECRET"))),
    )
    .set_redirect_uri(
        RedirectUrl::new(format!("{}/login/auth/google/redirect", base_url))
            .expect("Invalid Redirect URL"),
    );

    web::Data::new(client)
}