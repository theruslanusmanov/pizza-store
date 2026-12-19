use std::sync::Arc;
use anyhow::Error;
use mockall::automock;

/// A security service for handling JWT authentication.
pub type DynTokenService = Arc<dyn TokenService + Send + Sync>;

#[automock]
pub trait TokenService {
    fn new_token(&self, user_id: i64, email: &str) -> Result<String, Error>;

    fn get_user_id_from_token(&self, token: String) -> Result<i64, Error>;
}