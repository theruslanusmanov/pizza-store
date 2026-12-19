use crate::di::service_register::ServiceRegister;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use std::sync::Arc;
use tracing::info;
use anyhow::Error;
use crate::api::extractors::validation_extractor::ValidationExtractor;
use crate::core::users_service::UsersService;
use crate::domain::models::users::models::{LoginUserRequest, RegisterUserRequest, UserAuthenticationResponse};

pub struct UsersRouter;

impl UsersRouter {
    pub fn init(service_register: ServiceRegister) -> Router {
        Router::new()
            .route("/users", post(UsersRouter::register_user_endpoint))
            .route("/users", get(UsersRouter::get_users))
            .route("/user/login", post(UsersRouter::login_user_endpoint))
            .layer(Extension(service_register.users_service))
    }

    pub async fn register_user_endpoint(
        ValidationExtractor(request): ValidationExtractor<RegisterUserRequest>,
        Extension(users_service): Extension<Arc<dyn UsersService>>,
    ) -> Result<Json<UserAuthenticationResponse>, Error> {
        info!(
            "recieved request to create user {:?}/{:?}",
            request.user.email.as_ref().unwrap(),
            request.user.username.as_ref().unwrap()
        );

        let created_user = users_service.register_user(request.user).await?;

        Ok(Json(UserAuthenticationResponse { user: created_user }))
    }

    pub async fn login_user_endpoint(
        ValidationExtractor(request): ValidationExtractor<LoginUserRequest>,
        Extension(users_service): Extension<Arc<dyn UsersService + Send + Sync>>,
    ) -> Result<Json<UserAuthenticationResponse>,  Error> {
        info!(
            "recieved request to login user {:?}",
            request.user.email.as_ref().unwrap()
        );

        let created_user = users_service.login_user(request.user).await?;

        Ok(Json(UserAuthenticationResponse { user: created_user }))
    }

    pub async fn get_users(
        Extension(users_service): Extension<Arc<dyn UsersService + Send + Sync>>,
    ) -> impl IntoResponse {
        let users = users_service.get_users().await.unwrap();

        Json(users).into_response()
    }
}

