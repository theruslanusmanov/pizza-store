use async_trait::async_trait;
use mockall::automock;
use sqlx::FromRow;
use crate::domain::models::users::models::UserDto;

#[automock]
#[async_trait]
pub trait UsersRepository {
    async fn get_users(&self) -> anyhow::Result<Vec<UserDto>>;
}

#[derive(FromRow)]
pub struct GetUserQuery {
    pub id: i64,
    pub name: String,
}