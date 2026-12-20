use serde::{Deserialize, Serialize};
use crate::domain::models::profiles::ProfileDto;

#[derive(Deserialize, Default, Serialize)]
pub struct ProfileResponse {
    pub profile: ProfileDto,
}
