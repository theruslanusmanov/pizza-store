use crate::core::users_repository::UsersRepository;
use crate::domain::models::users::models::{LoginUserDto, UpdateUserDto, UserDto};
use anyhow::Error;
use async_trait::async_trait;
use std::sync::Arc;
use crate::core::users_service::UsersService;
use crate::core::utils::security_service::{DynSecurityService, SecurityService};
use crate::core::utils::token_service::{DynTokenService, TokenService};

pub struct PizzaUsersService {
    users_repository: Arc<dyn UsersRepository + Send + Sync>,
    security_service: Arc<dyn SecurityService + Send + Sync>,
    token_service: Arc<dyn TokenService + Send + Sync>,
}

impl PizzaUsersService {
    pub fn new(
        users_repository: Arc<dyn UsersRepository + Send + Sync>,
        security_service: DynSecurityService,
        token_service: DynTokenService,
    ) -> Self {
        Self {
            users_repository,
            security_service,
            token_service,
        }
    }
}

#[async_trait]
impl UsersService for PizzaUsersService {
    async fn get_users(&self) -> Result<Vec<UserDto>, Error> {
        let users = self
            .users_repository
            .get_users()
            .await?;

        Ok(users.into_iter().map(UserDto::from).collect())
    }

    async fn login_user(&self, request: LoginUserDto) -> Result<UserDto, Error> {
        todo!()
    }

    async fn get_current_user(&self, user_id: i64) -> Result<UserDto, Error> {
        todo!()
    }

    async fn updated_user(&self, user_id: i64, request: UpdateUserDto) -> Result<UserDto, Error> {
        todo!()
    }
}