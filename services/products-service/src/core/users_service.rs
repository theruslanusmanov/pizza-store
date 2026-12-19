use std::sync::Arc;
use crate::domain::models::users::models::{RegisterUserDto, UserDto};
use crate::domain::models::users::models::UpdateUserDto;
use crate::domain::models::users::models::LoginUserDto;
use anyhow::Error;
use async_trait::async_trait;
use mockall::automock;

pub type DynUsersService = Arc<dyn UsersService + Send + Sync>;

#[automock]
#[async_trait]
pub trait UsersService {
    async fn register_user(&self, request: RegisterUserDto) -> Result<UserDto, Error>;

    async fn login_user(&self, request: LoginUserDto) -> Result<UserDto, Error>;

    async fn get_current_user(&self, user_id: i64) -> Result<UserDto, Error>;

    async fn updated_user(&self, user_id: i64, request: UpdateUserDto) -> Result<UserDto, Error>;
}
