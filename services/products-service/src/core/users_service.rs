use crate::domain::models::users::models::UserDto;
use anyhow::Error;
use async_trait::async_trait;
use mockall::automock;

#[automock]
#[async_trait]
pub trait UsersService {
    async fn get_users(&self) -> Result<Vec<UserDto>, Error>;
}
