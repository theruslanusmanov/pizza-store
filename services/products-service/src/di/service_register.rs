use crate::connection_pool::PizzaConnectionPool;
use crate::core::cart_repository::CartRepository;
use crate::core::cart_service::CartService;
use crate::core::products_repository::ProductsRepository;
use crate::core::products_service::ProductsService;
use crate::core::users_repository::UsersRepository;
use crate::core::users_service::UsersService;
use crate::domain::repositories::cart_repository::PostgresCartRepository;
use crate::domain::repositories::products_repository::PostgresProductsRepository;
use crate::domain::repositories::users_repository::PostgresUsersRepository;
use crate::domain::services::cart_service::PizzaCartService;
use crate::domain::services::products_service::PizzaProductsService;
use crate::domain::services::users_service::PizzaUsersService;
use std::sync::Arc;
use tracing::info;
use crate::config::AppConfig;
use crate::core::utils::security_service::DynSecurityService;
use crate::core::utils::token_service::DynTokenService;
use crate::domain::services::utils::argon_security_service::ArgonSecurityService;
use crate::domain::services::utils::jwt_service::JwtService;

#[derive(Clone)]
pub struct ServiceRegister {
    pub products_service: Arc<dyn ProductsService + Send + Sync>,
    pub users_service: Arc<dyn UsersService + Send + Sync>,
    pub cart_service: Arc<dyn CartService + Send + Sync>,
    pub token_service: DynTokenService,
}

impl ServiceRegister {
    pub fn new(pool: PizzaConnectionPool , config: Arc<AppConfig>) -> Self {
        info!("initializing utility services...");
        let security_service = Arc::new(ArgonSecurityService::new(config.clone())) as DynSecurityService;
        let token_service = Arc::new(JwtService::new(config)) as DynTokenService;

        let products_repository = Arc::new(PostgresProductsRepository::new(pool.clone()))
            as Arc<dyn ProductsRepository + Send + Sync>;
        let products_service = Arc::new(PizzaProductsService::new(products_repository.clone()))
            as Arc<dyn ProductsService + Send + Sync>;

        let users_repository = Arc::new(PostgresUsersRepository::new(pool.clone()))
            as Arc<dyn UsersRepository + Send + Sync>;
        let users_service = Arc::new(PizzaUsersService::new(
            users_repository.clone(),
            security_service,
            token_service.clone(),
        ))
            as Arc<dyn UsersService + Send + Sync>;

        let cart_repository = Arc::new(PostgresCartRepository::new(pool.clone()))
            as Arc<dyn CartRepository + Send + Sync>;
        let cart_service = Arc::new(PizzaCartService::new(cart_repository.clone()))
            as Arc<dyn CartService + Send + Sync>;

        ServiceRegister {
            products_service,
            users_service,
            token_service,
            cart_service,
        }
    }
}
