use crate::connection_pool::PizzaConnectionPool;
use crate::core::products_repository::ProductsRepository;
use crate::core::products_service::ProductsService;
use crate::core::users_repository::UsersRepository;
use crate::core::users_service::UsersService;
use crate::domain::repositories::products_repository::PostgresProductsRepository;
use crate::domain::repositories::users_repository::PostgresUsersRepository;
use crate::domain::services::products_service::PizzaProductsService;
use crate::domain::services::users_service::PizzaUsersService;
use std::sync::Arc;

#[derive(Clone)]
pub struct ServiceRegister {
    pub products_service: Arc<dyn ProductsService + Send + Sync>,
    pub users_service: Arc<dyn UsersService + Send + Sync>,
}

impl ServiceRegister {
    pub fn new(pool: PizzaConnectionPool /*, config: Arc<AppConfig>*/) -> Self {
        let products_repository = Arc::new(PostgresProductsRepository::new(pool.clone()))
            as Arc<dyn ProductsRepository + Send + Sync>;
        let products_service = Arc::new(PizzaProductsService::new(products_repository.clone()))
            as Arc<dyn ProductsService + Send + Sync>;

        let users_repository = Arc::new(PostgresUsersRepository::new(pool.clone()))
            as Arc<dyn UsersRepository + Send + Sync>;
        let users_service = Arc::new(PizzaUsersService::new(users_repository.clone()))
            as Arc<dyn UsersService + Send + Sync>;

        ServiceRegister {
            products_service,
            users_service,
        }
    }
}
