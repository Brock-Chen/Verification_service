#[derive(Debug)]
pub struct ReturnMsg<T> {
    pub data: Result<T, String>,
    pub error: i32
}

impl<T> ReturnMsg<T> {
    fn new(data: Result<T, String>, error: i32) -> Self {
        Self { data, error }
    }
}

pub mod account {
    use diesel::prelude::*;
    use crate::establish_connection;
    use crate::models::{ Account, NewAccount };
    use crate::schema::account::dsl::account as acc;
    use crate::schema::account::email;
    use super::ReturnMsg;

    pub fn create_account(info: NewAccount) -> ReturnMsg<String> {
        let connection = &mut establish_connection();
        use crate::schema::account;

        let account = diesel::insert_into(account::table)
            .values(info)
            .returning(Account::as_returning())
            .get_result(connection);

        match account {
            Ok(info) => ReturnMsg::new(Ok(info.id.to_string()), 0),
            Err(e) => ReturnMsg::new(Err(format!("{e}")), 999)
        }
    }

    pub fn get_account(mail: String) -> ReturnMsg<Account> {
        let connection = &mut establish_connection();

        let account = acc
            .filter(email.like(format!("%{mail}%")))
            .select(Account::as_select())
            .first(connection)
            .optional();

        match account {
            Ok(Some(info)) => ReturnMsg::new(Ok(info), 0),
            Ok(None) => ReturnMsg::new(Err(format!("email is not found ,email: {}", mail)), 1),
            Err(e) => ReturnMsg::new(Err(format!("{e}")), 999)
        }
    }

    pub fn email_verification(mail: String) -> ReturnMsg<String> {
        let connection = &mut establish_connection();
        use crate::schema::account;

        let result = diesel::update(account::table.filter(account::email.eq(mail.clone())))
            .set(account::verified.eq(true))
            .execute(connection)
            .optional();

        match result {
            Ok(Some(rows)) => if rows > 0 {
                ReturnMsg::new(Ok(format!("success update {rows} rows")), 0)
            } else {
                ReturnMsg::new(Ok(String::from("nothing to change")), 0)
            },
            Ok(None) => ReturnMsg::new(Err(format!("mail is not found {mail}")), 1),
            Err(e) => ReturnMsg::new(Err(format!("{e}")), 999)
        }
    }

    pub fn reset_password(mail: String, password: String) -> ReturnMsg<String> {
        let connection = &mut establish_connection();
        use crate::schema::account;

        let result = diesel::update(account::table.filter(account::email.eq(mail.clone())))
            .set(account::hashed_password.eq(password))
            .execute(connection)
            .optional();

        match result {
            Ok(Some(rows)) => if rows > 0 {
                ReturnMsg::new(Ok(format!("success update {rows} rows")), 0)
            } else {
                ReturnMsg::new(Ok(String::from("nothing to change")), 99)
            },
            Ok(None) => ReturnMsg::new(Err(format!("mail is not found {mail}")), 1),
            Err(e) => ReturnMsg::new(Err(format!("{e}")), 999)
        }
    }
}