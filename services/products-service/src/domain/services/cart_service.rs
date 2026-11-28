use crate::core::cart_repository::CartRepository;
use crate::domain::models::cart::models::CartDto;
use anyhow::Error;
use async_trait::async_trait;
use std::sync::Arc;
use crate::core::cart_service::CartService;

pub struct PizzaCartService {
    cart_repository: Arc<dyn CartRepository + Send + Sync>,
}

impl PizzaCartService {
    pub fn new(cart_repository: Arc<dyn CartRepository + Send + Sync>) -> Self {
        Self {
            cart_repository
        }
    }
}

#[async_trait]
impl CartService for PizzaCartService {
    async fn get_cart(&self) -> Result<Vec<CartDto>, Error> {
        let cart = self
            .cart_repository
            .get_cart()
            .await?;

        Ok(cart.into_iter().map(CartDto::from).collect())
    }
}