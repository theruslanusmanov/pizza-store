use crate::di::service_register::ServiceRegister;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Extension, Json, Router};
use std::sync::Arc;
use crate::core::cart_service::CartService;

pub struct CartRouter;

impl CartRouter {
    pub fn init(service_register: ServiceRegister) -> Router {
        Router::new()
            .route("/cart", get(CartRouter::get_cart))
            .layer(Extension(service_register.cart_service))
    }

    pub async fn get_cart(
        Extension(cart_service): Extension<Arc<dyn CartService + Send + Sync>>,
    ) -> impl IntoResponse {
        let cart = cart_service.get_cart().await.unwrap();

        Json(cart).into_response()
    }
}

