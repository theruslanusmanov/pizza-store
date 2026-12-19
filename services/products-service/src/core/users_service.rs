use crate::domain::models::users::models::UserDto;
use crate::domain::models::users::models::UpdateUserDto;
use crate::domain::models::users::models::LoginUserDto;
use anyhow::Error;
use async_trait::async_trait;
use mockall::automock;

#[automock]
#[async_trait]
pub trait UsersService {
    async fn get_users(&self) -> Result<Vec<UserDto>, Error>;

    async fn login_user(&self, request: LoginUserDto) -> Result<UserDto, Error>;

    async fn get_current_user(&self, user_id: i64) -> Result<UserDto, Error>;

    async fn updated_user(&self, user_id: i64, request: UpdateUserDto) -> Result<UserDto, Error>;
}
