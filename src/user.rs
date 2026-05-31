use crate::wallet::Wallet;

pub struct User {
    pub username: String,
    pub wallet: Wallet,
}

impl User {
    pub fn new(username: &str) -> Self {
        Self {
            username: username.to_string,
            wallet: Wallet::new(username),
        }
    }
}