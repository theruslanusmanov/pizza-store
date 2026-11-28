use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub password: String,
}