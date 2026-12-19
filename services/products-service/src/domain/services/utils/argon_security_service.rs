use crate::config::AppConfig;
use std::sync::Arc;
use anyhow::Error;
use argon2::Config;
use crate::core::errors::ConduitError;
use crate::core::utils::security_service::SecurityService;

pub struct ArgonSecurityService {
    config: Arc<AppConfig>,
}

impl ArgonSecurityService {
    pub fn new(config: Arc<AppConfig>) -> Self {
        Self { config }
    }
}

impl SecurityService for ArgonSecurityService {
    fn hash_password(&self, raw_password: &str) -> Result<String, Error> {
        let password_bytes = raw_password.as_bytes();
        let hashed_password = argon2::hash_encoded(password_bytes, self.config.argon_salt.as_bytes(), &Config::default()).unwrap();

        Ok(hashed_password)
    }

    fn verify_password(&self, stored_password: &str, attempted_password: String) -> Result<bool, Error> {
        let hashes_match = argon2::verify_encoded(stored_password, attempted_password.as_bytes())
            .map_err(|err| ConduitError::InternalServerErrorWithContext(err.to_string()))?;

        Ok(hashes_match)
    }
}
