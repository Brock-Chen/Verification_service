// @generated automatically by Diesel CLI.

diesel::table! {
    account (id) {
        id -> Int8,
        #[max_length = 255]
        username -> Varchar,
        #[max_length = 100]
        email -> Varchar,
        hashed_password -> Text,
        verified -> Bool,
        create_time -> Timestamp,
    }
}
