use std::collections::HashMap;
use crate::transaction::Transaction;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Ledger {
    balances: HashMap<String, u64>,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            balances: HashMap::new(),
        }
    }

    pub fn apply_transaction(&mut self, tx: &Transaction) -> bool {
        if tx.sender != "Network" {
            self.register_user(&tx.sender);
        }
        if tx.receiver != "Network" {
            self.register_user(&tx.receiver);
        }

        let sender_balance = self.get_balance(&tx.sender);

        // prevent negative balance
        if sender_balance < tx.amount as u64 {
            return false;
        }


        // take amount from sender
        self.balances.insert(tx.sender.clone(), sender_balance - tx.amount as u64);

        // add amount to receiver
        let receiver_balance = self.balances.get(&tx.receiver).copied().unwrap_or(0);
        self.balances.insert(tx.receiver.clone(), receiver_balance + tx.amount as u64);
        
        true
    }

    pub fn update_balance(&mut self, sender: &str, receiver: &str, amount: u32) {
        if sender != "Network" {
            self.register_user(sender);
        }
        if receiver != "Network" {
            self.register_user(receiver);
        }
        
        let amt = amount as u64;

        if sender != "Network" {
            let sender_bal = self.get_balance(sender);
            self.balances.insert(sender.to_string(), sender_bal.saturating_sub(amt));
        }

        let recv_bal = self.get_balance(receiver);
        self.balances.insert(receiver.to_string(), recv_bal + amt);
    }

    pub fn register_user(&mut self, user: &str) {
        self.balances.entry(user.to_string()).or_insert(0);
    }

    // get user balance
    pub fn get_balance(&self, user: &str) -> u64 {
        *self.balances.get(user).unwrap_or(&0)
    }

    pub fn all_balances(&self) -> &HashMap<String, u64> {
        &self.balances
    }

    pub fn all_balances_sorted(&self) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self
            .balances
            .iter()
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    }
}