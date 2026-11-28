use anyhow::Error;
use async_trait::async_trait;
use mockall::automock;
use crate::domain::models::cart::models::CartDto;

#[automock]
#[async_trait]
pub trait CartService {
    async fn get_cart(&self) -> Result<Vec<CartDto>, Error>;
}
