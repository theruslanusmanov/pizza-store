use crate::connection_pool::PizzaConnectionPool;
use crate::core::cart_repository::CartRepository;
use crate::domain::models::cart::models::CartDto;
use async_trait::async_trait;
use sqlx::{FromRow, query_as};

#[derive(FromRow)]
struct GetCartQuery {
    pub id: i64,
}

#[derive(Clone)]
pub struct PostgresCartRepository {
    pool: PizzaConnectionPool,
}

impl PostgresCartRepository {
    pub fn new(pool: PizzaConnectionPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CartRepository for PostgresCartRepository {
    async fn get_cart(&self) -> anyhow::Result<Vec<CartDto>> {
        // let product = CartDto {
        //     id: 0,
        //     name: "Pizza 1".to_string(),
        // };
        // Ok(vec![product])
        let cart: Vec<CartDto> = query_as!(CartDto, "SELECT * FROM cart")
            .fetch_all(&self.pool)
            .await?;

        Ok(cart)
    }
}
