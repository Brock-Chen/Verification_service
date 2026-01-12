use actix_web::web;
use std::sync::Arc;
use redis::{ AsyncCommands, RedisError, aio::MultiplexedConnection };

pub struct RedisConn;

impl RedisConn {
    fn new(conn_redis: web::Data<Arc<MultiplexedConnection>>) -> MultiplexedConnection {
        let arc_ref_conn: &Arc<MultiplexedConnection> = conn_redis.get_ref();
        (**arc_ref_conn).clone()  // double deref
    }

    pub async fn set_email_code(conn_redis: web::Data<Arc<MultiplexedConnection>>, email: String, code: u32) {
        let mut conn = Self::new(conn_redis);
        let _: Result<(), _> = conn.set_ex(email, code, 300).await;
    }

    pub async fn get_email_code(conn_redis: web::Data<Arc<MultiplexedConnection>>, email: String) -> u32 {
        let mut conn = Self::new(conn_redis);
        let get_code: Result<Option<u32>, RedisError> = conn.get(email).await;
        match get_code {
            Ok(Some(code)) => return code,
            Ok(None) => return 1,
            Err(e) => {
                println!("{e}");
                return 0
            }
        }
    }

    pub async fn set_nonce(conn_redis: web::Data<Arc<MultiplexedConnection>>, state: String, nonce: String) {
        let mut conn = Self::new(conn_redis);
        let _: Result<(), _> = conn.set_ex(state, nonce, 600).await;
    }

    pub async fn get_nonce(conn_redis: web::Data<Arc<MultiplexedConnection>>, state: String) -> u32 {
        let mut conn = Self::new(conn_redis);
        let get_nonce: Result<Option<u32>, RedisError> = conn.get(state).await;
        match get_nonce {
            Ok(Some(nonce)) => return nonce,
            Ok(None) => return 1,
            Err(_e) => return 0
        }
    }
    
}