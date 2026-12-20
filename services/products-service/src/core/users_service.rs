use std::sync::Arc;
use crate::domain::models::users::requests::{RegisterUserDto, UserDto, LoginUserDto, UpdateUserDto};
use async_trait::async_trait;
use mockall::automock;
use crate::core::errors::ConduitResult;

pub type DynUsersService = Arc<dyn UsersService + Send + Sync>;

#[automock]
#[async_trait]
pub trait UsersService {
    async fn register_user(&self, request: RegisterUserDto) -> ConduitResult<UserDto>;

    async fn login_user(&self, request: LoginUserDto) -> ConduitResult<UserDto>;

    async fn get_current_user(&self, user_id: i64) -> ConduitResult<UserDto>;

    async fn updated_user(&self, user_id: i64, request: UpdateUserDto) -> ConduitResult<UserDto>;
}
