use crate::transaction::Transaction;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Wallet {
    pub owner: String,
}

impl Wallet {
    pub fn new (owner: &str) -> Self {
        Self {
            owner: owner.to_string(),
        }
    }

    pub fn create_transaction(&self, to: &str, amount: u32) -> Transaction {
        Transaction {
            sender: self.owner.clone(),
            receiver: to.to_string(),
            amount,
        }
    }

    pub fn send(&self, to: &Wallet, amount: u32) -> Transaction {
        self.create_transaction(&to.owner, amount)
    }
}