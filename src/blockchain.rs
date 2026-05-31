use crate::block::Block;
use crate::ledger::Ledger;
use crate::transaction::Transaction;
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::File;
use std::io::Write;

#[derive(Serialize, Deserialize, Debug)]
pub struct Blockchain {
    pub blocks: Vec<Block>,
    pub difficulty: usize,
    pub ledger: Ledger,
    pub mempool: Vec<Transaction>, // Pending txs
    pub max_txs_per_block: usize,
}

impl Blockchain {
    pub fn new(difficulty: usize) -> Self {
        let mut ledger = Ledger::new();
        let genesis = Block::genesis(difficulty);
        // Initialize balances based on genesis
        for tx in &genesis.transactions {
            ledger.update_balance(&tx.sender, &tx.receiver, tx.amount);
        }
        Self {
            blocks: vec![genesis],
            difficulty, // numbers of leading zeros required in hash
            ledger,
            mempool: Vec::new(),
            max_txs_per_block: 1000, // default max txs per block
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction, auto_mine: bool) {
        if tx.sender != "Network" {
            self.register_user(&tx.sender);
        }
        if tx.receiver != "Network" {
            self.register_user(&tx.receiver);
        }
        let pending_outgoing: u64 = self
            .mempool
            .iter()
            .filter(|t| t.sender == tx.sender)
            .map(|t| t.amount as u64)
            .sum();
        let sender_balance = self.ledger.get_balance(&tx.sender);
        if tx.sender != "Network" && sender_balance < tx.amount as u64 {
            println!("transaction from {} rejected: insufficient balance.", tx.sender);
            return;
        }
        self.mempool.push(tx);
        if auto_mine {
            if self.mempool.len() >= self.max_txs_per_block {
                self.mine_pending_transactions();
            }
        }
    }

    pub fn mine_pending_transactions(&mut self) {
        while !self.mempool.is_empty() {
            let tx_chunk: Vec<Transaction> = self
                .mempool
                .drain(0..self.mempool.len().min(self.max_txs_per_block))
                .collect();
            let prev_hash = self.blocks.last().unwrap().hash.clone();
            let index = self.blocks.len() as u32;
            let block = Block::new(index, tx_chunk.clone(), &prev_hash, self.difficulty);
            // Apply transactions to the ledger
            for tx in &tx_chunk {
                self.ledger.update_balance(&tx.sender, &tx.receiver, tx.amount);
            }
            self.blocks.push(block);
        }
    }

    pub fn print_chain(&self) {
        for block in &self.blocks {
            println!("{}", block);
        }
    }

    pub fn register_user(&mut self, user: &str) {
        self.ledger.register_user(user);
    }

    pub fn fund_user(&mut self, user: &str, amount: u64) {
        let tx = Transaction::new("Network", user, amount as u32);
        self.add_transaction(tx, true);
    }

    pub fn save_to_file(&self, path: &str) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(&self).expect("Failed to serialize blockchain");
        let mut file = File::create(path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn load_from_file(path: &str) -> Option<Self> {
        let data = fs::read_to_string(path).ok()?;
        let blockchain: Self = serde_json::from_str(&data).ok()?;
        Some(blockchain)
    }
}