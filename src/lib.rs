use diesel::prelude::*;
use redis::{ Client, aio::MultiplexedConnection, RedisResult };
use actix_web::web;
use std::{ env, sync::Arc };

pub mod models;
pub mod schema;
pub mod sql;

pub fn establish_connection() -> PgConnection {
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    PgConnection::establish(&database_url)
        .unwrap_or_else(|_| panic!("Error connecting to {}", database_url))
}

pub async fn redis_initialization() -> RedisResult<web::Data<Arc<MultiplexedConnection>>> {
    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");
    let client = Client::open(redis_url)?;
    let conn = client.get_multiplexed_async_connection().await?;

    Ok(web::Data::new(Arc::new(conn)))
}