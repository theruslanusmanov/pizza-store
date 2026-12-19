use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
pub struct UserDto {
    pub id: i64,
    pub username: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Validate, Default)]
pub struct RegisterUserRequest {
    #[validate]
    pub user: RegisterUserDto,
}

#[derive(Serialize, Deserialize, Debug, Validate)]
pub struct LoginUserRequest {
    #[validate]
    pub user: LoginUserDto,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct UpdateUserRequest {
    pub user: UpdateUserDto,
}

#[derive(Clone, Serialize, Deserialize, Debug, Validate, Default)]
pub struct RegisterUserDto {
    #[validate(required, length(min = 1))]
    pub username: Option<String>,
    #[validate(required, length(min = 1), email(message = "email is invalid"))]
    pub email: Option<String>,
    #[validate(required, length(min = 1))]
    pub password: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Validate)]
pub struct LoginUserDto {
    #[validate(required, length(min = 1), email(message = "email is invalid"))]
    pub email: Option<String>,
    #[validate(required, length(min = 1))]
    pub password: Option<String>,
}

#[derive(Deserialize, Serialize, Debug, Default)]
pub struct UpdateUserDto {
    pub email: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub bio: Option<String>,
    pub image: Option<String>,
}

impl RegisterUserDto {
    pub fn new_stub() -> Self {
        Self {
            username: Some(String::from("stub username")),
            email: Some(String::from("stub email")),
            password: Some(String::from("stub password")),
        }
    }
}

impl LoginUserDto {
    pub fn new_stub() -> Self {
        Self {
            email: Some(String::from("stub email")),
            password: Some(String::from("stub password")),
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct UserAuthenticationResponse {
    pub user: UserDto,
}

impl UserAuthenticationResponse {
    pub fn new(
        id: i64,
        username: String,
        email: String,
        // unfortunately, while our implementation returns thes optional fields as empty strings,
        // the realworld demo API enables nullable serializing by default, so we have to wrap these
        // strings as `Option` option values for now
        bio: Option<String>,
        image: Option<String>,
        token: String,
    ) -> Self {
        UserAuthenticationResponse {
            user: UserDto {
                id,
                username,
                // email,
                // bio,
                // image,
                // token,
            },
        }
    }
}
