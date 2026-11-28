use lazy_static::lazy_static;
use std::sync::Arc;
use tracing::info;

use crate::core::products_service::ProductsService;
use crate::di::service_register::ServiceRegister;
use crate::domain::models::products::models::ProductsDto;

lazy_static! {
    static ref TEST_USER_1_USERNAME: &'static str = "testuser1";
    static ref TEST_USER_1_EMAIL: &'static str = "testuser1@gmail.com";
    static ref TEST_USER_1_PASSWORD: &'static str = "testuser1";
    static ref TEST_USER_2_USERNAME: &'static str = "testuser2";
    static ref TEST_USER_2_EMAIL: &'static str = "testuser2@gmail.com";
    static ref TEST_USER_2_PASSWORD: &'static str = "testuser2";
    static ref TEST_USER_3_USERNAME: &'static str = "testuser3";
    static ref TEST_USER_3_EMAIL: &'static str = "testuser3@gmail.com";
    static ref TEST_USER_3_PASSWORD: &'static str = "testuser3";
}

pub struct PizzastoreSeedService {
    products_service: Arc<dyn ProductsService + Send + Sync>,
}

impl PizzastoreSeedService {
    pub fn new(service_register: ServiceRegister) -> Self {
        Self {
            products_service: service_register.products_service,
        }
    }

    pub async fn seed(&self) -> anyhow::Result<()> {
        // let product_1 = self
        //     .products_service
        //     .create_product(
        //         created_user_1.id,
        //         String::from("testuser1 product 1"),
        //         String::from("testuser1 description 1"),
        //         String::from("testuser1 body 1"),
        //         vec![String::from("tag1"), String::from("tag2")],
        //     )
        //     .await?;
        //
        // self.products_service
        //     .create_product(
        //         created_user_1.id,
        //         String::from("testuser1 product 2"),
        //         String::from("testuser1 description 2"),
        //         String::from("testuser1 body 2"),
        //         vec![String::from("tag2"), String::from("tag3")],
        //     )
        //     .await?;
        //
        // self.products_service
        //     .create_product(
        //         created_user_2.id,
        //         String::from("testuser2 product 1"),
        //         String::from("testuser2 description 1"),
        //         String::from("testuser2 body 1"),
        //         vec![],
        //     )
        //     .await?;

        info!("products created, seeding comments...");

        info!("seed ran successfully!");

        Ok(())
    }
}
