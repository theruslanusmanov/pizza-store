use crate::domain::models::users::models::UserDto;
use anyhow::Error;
use async_trait::async_trait;
use mockall::automock;

#[automock]
#[async_trait]
pub trait UsersService {
    async fn get_users(&self) -> Result<Vec<UserDto>, Error>;

    async fn login_user(&self, request: LoginUserDto) -> Result<UserDto>;

    async fn get_current_user(&self, user_id: i64) -> Result<UserDto>;

    async fn updated_user(&self, user_id: i64, request: UpdateUserDto) -> Result<UserDto>;
}
