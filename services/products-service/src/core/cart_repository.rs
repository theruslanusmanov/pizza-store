use async_trait::async_trait;
use mockall::automock;
use sqlx::FromRow;
use crate::domain::models::cart::models::CartDto;

#[automock]
#[async_trait]
pub trait CartRepository {
    async fn get_cart(&self) -> anyhow::Result<Vec<CartDto>>;
}

#[derive(FromRow)]
pub struct GetCartQuery {
    pub id: i64,
    pub name: String,
}