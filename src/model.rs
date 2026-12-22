use sqlx::FromRow;
use serde::Serialize;


#[derive(Debug, FromRow, Serialize)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct CreateUserInput {
    pub name: String,
    pub email: String,
}


