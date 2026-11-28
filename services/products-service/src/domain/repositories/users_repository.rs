use crate::connection_pool::PizzaConnectionPool;
use crate::core::users_repository::UsersRepository;
use crate::domain::models::users::models::UserDto;
use async_trait::async_trait;
use sqlx::{FromRow, query_as};

#[derive(FromRow)]
struct GetUserQuery {
    pub id: i64,
    pub name: String,
    pub password: String,
}

#[derive(Clone)]
pub struct PostgresUsersRepository {
    pool: PizzaConnectionPool,
}

impl PostgresUsersRepository {
    pub fn new(pool: PizzaConnectionPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UsersRepository for PostgresUsersRepository {
    async fn get_users(&self) -> anyhow::Result<Vec<UserDto>> {
        let users: Vec<UserDto> = query_as!(UserDto, "SELECT * FROM users")
            .fetch_all(&self.pool)
            .await?;

        Ok(users)
    }
}
