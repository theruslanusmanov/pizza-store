use std::sync::Arc;
use mockall::automock;
use anyhow::Error;

/// A security service for handling JWT authentication.
pub type DynSecurityService = Arc<dyn SecurityService + Send + Sync>;

#[automock]
pub trait SecurityService {
    fn hash_password(&self, raw_password: &str) -> Result<String, Error>;

    fn verify_password(&self, stored_password: &str, attempted_password: String) -> Result<bool, Error>;
}