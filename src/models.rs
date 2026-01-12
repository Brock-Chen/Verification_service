use diesel::prelude::*;
use crate::schema::{ account };
use serde::{ Deserialize };
use std::time::SystemTime; 

#[derive(Queryable, Selectable)]
#[diesel(table_name = account)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Account {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub hashed_password: String,
    pub verified: bool,
    pub create_time: SystemTime
}

#[derive(Insertable, Deserialize)]
#[diesel(table_name = account)]
pub struct NewAccount {
    pub username: String,
    pub email: String,
    pub hashed_password: String
}