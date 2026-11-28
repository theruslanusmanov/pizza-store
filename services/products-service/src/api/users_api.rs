use crate::di::service_register::ServiceRegister;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Extension, Json, Router};
use std::sync::Arc;
use crate::core::users_service::UsersService;

pub struct UsersRouter;

impl UsersRouter {
    pub fn init(service_register: ServiceRegister) -> Router {
        Router::new()
            .route("/users", get(get_users))
            .layer(Extension(service_register.users_service))
    }
}

pub async fn get_users(
    Extension(users_service): Extension<Arc<dyn UsersService + Send + Sync>>,
) -> impl IntoResponse {
    let users = users_service.get_users().await.unwrap();

    Json(users).into_response()
}
