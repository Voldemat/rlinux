use crate::config::file::UserConfig;

pub struct User {
    pub name: String,
    pub keys: Vec<russh::keys::PublicKey>,
    pub otp_secret: totp_rs::Secret,
}

impl TryFrom<UserConfig> for User {
    type Error = String;

    fn try_from(value: UserConfig) -> Result<Self, Self::Error> {
        let otp_secret: [u8; 20] = std::fs::read(value.otp_secret_path)
            .map_err(|e| {
                format!(
                    "Failed to read otp secret for user {}: {}",
                    value.username, e
                )
            })?
            .as_slice()
            .try_into()
            .map_err(|_| "Otp secret file must be 20 bytes long".to_string())?;
        let keys = value
            .key_paths
            .iter()
            .map(|key_path| {
                let key = std::fs::read_to_string(key_path).map_err(|e| {
                    format!(
                        "Failed to read user {} public key {}: {}",
                        value.username,
                        key_path.display(),
                        e
                    )
                })?;
                russh::keys::PublicKey::from_openssh(&key).map_err(|e| {
                    format!(
                        "Failed to parse user {} public key {}: {}",
                        value.username,
                        key_path.display(),
                        e
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(User {
            name: value.username,
            otp_secret: totp_rs::Secret::new_stack(otp_secret),
            keys,
        })
    }
}

pub struct UserRegistry {
    users: Vec<User>,
}

impl UserRegistry {
    pub fn new(users: Vec<User>) -> Self {
        Self { users }
    }

    pub fn is_authorized_key(
        &self,
        username: &str,
        public_key: &russh::keys::PublicKey,
    ) -> bool {
        self.users
            .iter()
            .any(|user| user.name == username && user.keys.contains(public_key))
    }

    pub fn get_otp_secret(&self, username: &str) -> Option<&totp_rs::Secret> {
        self.users
            .iter()
            .find(|user| user.name == username)
            .map(|user| &user.otp_secret)
    }
}
