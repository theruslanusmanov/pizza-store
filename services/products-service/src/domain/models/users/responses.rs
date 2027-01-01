use serde::{Deserialize, Serialize};
use crate::domain::models::users::requests::UserDto;

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct UserAuthenticationResponse {
    pub user: UserDto,
}

impl UserAuthenticationResponse {
    pub fn new(
        id: i64,
        username: String,
        email: String,
        // unfortunately, while our implementation returns thes optional fields as empty strings,
        // the realworld demo API enables nullable serializing by default, so we have to wrap these
        // strings as `Option` option values for now
        // bio: Option<String>,
        // image: Option<String>,
        token: String,
    ) -> Self {
        UserAuthenticationResponse {
            user: UserDto {
                id,
                username,
                email,
                // bio,
                // image,
                token,
            },
        }
    }
}
