use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;

use crate::transaction::Transaction;

#[derive(Serialize, Deserialize, Debug)]
pub struct Block {
    pub index: u32,
    pub timestamp: String,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Block #{}", self.index)?;
        writeln!(f, "Timestamp: {}", self.timestamp)?;
        writeln!(f, "Previous Hash: {}", self.previous_hash)?;
        writeln!(f, "Hash: {}", self.hash)?;
        writeln!(f, "Nonce: {}", self.nonce)?;
        writeln!(f, "Transactions:")?;
        for tx in &self.transactions {
            writeln!(f, "  {}", tx)?; // uses Transaction's Display here
        }
        Ok(())
    }
}

impl Block {
    pub fn genesis(difficulty: usize) -> Self {
        let transactions = vec![Transaction {
            sender: "Network".to_string(),
            receiver: "Alice".to_string(),
            amount: 100,
        }];
        Self::new(0, transactions, "0", difficulty)
    }

    fn serialize_transactions(transactions: &[Transaction]) -> String {
        transactions
            .iter()
            .map(|tx| tx.to_string())
            .collect::<Vec<String>>()
            .join(";")
    }

    pub fn calculate_hash(
        index: u32,
        timestamp: &str,
        transactions: &[Transaction],
        previous_hash: &str,
        nonce: u64,
    ) -> String {
        let tx_data = Self::serialize_transactions(transactions);
        let content = format!("{}{}{}{}{}", index, timestamp, tx_data, previous_hash, nonce);
        format!("{:x}", Sha256::digest(content.as_bytes()))
    }

    // create new block
    pub fn new(
        index: u32,
        transactions: Vec<Transaction>,
        previous_hash: &str,
        difficulty: usize,
    ) -> Self {
        let timestamp = Utc::now().to_rfc3339();
        let mut nonce = 0;
        let mut hash = String::new();
        // mining loop
        loop {
            hash = Self::calculate_hash(index, &timestamp, &transactions[..], previous_hash, nonce);
            if hash.starts_with(&"0".repeat(difficulty)) {
                break;
            }
            nonce += 1;
        }
        Self {
            index,
            timestamp,
            transactions,
            previous_hash: previous_hash.to_string(),
            hash,
            nonce,
        }
    }
}