mod transaction;
mod blockchain;
mod wallet;
mod ledger;
mod block;

use block::Block;
use transaction::Transaction;
use wallet::Wallet;
use ledger::Ledger;
use blockchain::Blockchain;
use rand::Rng;
use std::thread;
use std::time::{Duration, Instant};

use sha2::{Sha256, Digest};
use chrono::Utc;
use std::fmt;

use std::io::{self, Write};
use std::fs;
use std::fs::File;

fn main() {
    let difficulty = 1; // number of leading zeros required in hash
    let mut blockchain = if let Some(loaded) = Blockchain::load_from_file("chain.json") {
        println!("Loaded existing blockchain from file.");
        loaded
    } else {
        println!("Creating new blockchain...");
        Blockchain::new(difficulty)
    };

    // Example wallets
    let alice = Wallet::new("Alice");
    blockchain.ledger.register_user(&alice.owner);

    let bob = Wallet::new("Bob");
    blockchain.ledger.register_user(&bob.owner);

    let charlie = Wallet::new("Charlie");
    blockchain.ledger.register_user(&charlie.owner);

    loop {
        println!("\n=== TinyBlockchain CLI ===");
        println!("1. View blockchain");
        println!("2. View balances");
        println!("3. Send transaction");
        println!("4. Mine pending transactions");
        println!("5. Fund user");
        println!("6. Check chain validity");
        println!("7. Stress test");
        println!("8. Exit");
        print!("Choose an option: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice = choice.trim();

        match choice {
            "1" => {
                println!("\nBlockchain:");
                blockchain.print_chain();
            }
            "2" => {
                println!("----------");
                for (user, balance) in blockchain.ledger.all_balances_sorted() {
                println!("Balance of {}: {}", user, balance);
                }
                println!("----------");
            }
            "3" => {
                println!("----------");
                let sender = prompt("Sender: ");
                let receiver = prompt("Receiver: ");
                let amount: u32 = prompt("Amount: ").parse().unwrap_or(0);

                let tx = Transaction::new(&sender, &receiver, amount);
                
                blockchain.add_transaction(tx, true);
                println!("Transaction queued (will be mined on next block).");
                println!("----------");
            }
            "4" => {
                println!("Mining pending transactions...");
                blockchain.mine_pending_transactions();
                println!("Mining complete.");
            }
            "5" => {
                println!("----------");
                let user = prompt("User to fund: ");
                let amount: u64 = prompt("Amount: ").parse().unwrap_or(0);
                blockchain.fund_user(&user, amount);
                println!("Funded {} with {} units.", user, amount);
                println!("----------");
            }
            "6" => {
                println!("Checking blockchain validity...");
                if is_chain_valid(&blockchain.blocks, difficulty) {
                    println!("Blockchain is VALID.");
                } else {
                    println!("Blockchain is INVALID!");
                }
            }
            "7" => {
            // Step 1: collect user names into owned Strings
            let users_vec: Vec<String> = blockchain
                .ledger
                .all_balances()
                .keys()
                .cloned()
                .collect();

            // Step 2: convert to Vec<&str> referencing the owned Strings
            let users: Vec<&str> = users_vec.iter().map(|s| s.as_str()).collect();


            let txs_per_second: u32 = prompt("Transactions per second: ").parse().unwrap_or(5);
            let duration_seconds: u64 = prompt("Duration (seconds): ").parse().unwrap_or(10);

            // Step 3: pass reference to simulate_transactions
            simulate_transactions(&mut blockchain, &users, txs_per_second, duration_seconds);

            println!("Final balances:");
            for (user, bal) in blockchain.ledger.all_balances_sorted() {
                println!("{}: {}", user, bal);
            }
            }
            "8" => {
                println!("Saving blockchain to file...");
                blockchain.save_to_file("chain.json").expect("Failed to save blockchain");  
                println!("Exiting...");
                break;
            }
            _ => println!("Invalid choice."),
        }
    }
}

/// Simple input prompt helper
fn prompt(msg: &str) -> String {
    print!("{}", msg);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}


fn is_chain_valid(blockchain: &Vec<Block>, difficulty: usize) -> bool {
    for i in 1..blockchain.len() {
        let current = &blockchain[i];
        let previous = &blockchain[i - 1];

        let calculated_hash = Block::calculate_hash(
        current.index,
        &current.timestamp,
        &current.transactions[..],
        &current.previous_hash,
        current.nonce
    );

        if current.hash != calculated_hash {
            println!("Block #{} has an invalid hash!", i);
            return false;
        }

        if !current.hash.starts_with(&"0".repeat(difficulty)) {
            println!("Block #{} does not meet difficulty!", i);
            return false;
        }

        if current.previous_hash != previous.hash {
            println!("Block #{} has an invalid previous hash!", i);
            return false;
        }
    }

    true
}

fn get_balance(blockchain: &[Block], address: &str) -> i32 {
    let mut balance: i32 = 0;

    for block in blockchain {
        for tx in &block.transactions {
            if tx.sender == address {
                balance -= tx.amount as i32;
            } else if tx.receiver == address {
                balance += tx.amount as i32;
            }
        }
    }

    balance
}

pub fn simulate_transactions(blockchain: &mut Blockchain, users: &[&str], txs_per_second: u32, duration_seconds: u64) {
    let mut rng = rand::thread_rng();
    let start = Instant::now();

    for _second in 0..duration_seconds {
        let mut txs_this_second = 0;

        while txs_this_second < txs_per_second {
            // Filter users with positive balance
            let eligible_senders: Vec<&str> = users
                .iter()
                .copied()
                .filter(|&u| blockchain.ledger.get_balance(u) > 0)
                .collect();

            if eligible_senders.is_empty() {
                break; // no one can send
            }

            let sender = eligible_senders[rng.gen_range(0..eligible_senders.len())];
            let sender_balance = blockchain.ledger.get_balance(sender);

            let mut receiver_index = rng.gen_range(0..users.len());
            while users[receiver_index] == sender {
                receiver_index = rng.gen_range(0..users.len());
            }
            let receiver = users[receiver_index];

            let amount = rng.gen_range(1..=sender_balance);
            let tx = Transaction::new(sender, receiver, amount as u32);

            blockchain.add_transaction(tx, false); // don't auto mine
            println!("{} - Simulated transaction {} -> {}: {}", _second, sender, receiver, amount);
            txs_this_second += 1;
        }

        // Mine all transactions generated this second
        //blockchain.mine_pending_transactions();

        // Sleep to simulate real time per second
        let elapsed = start.elapsed();
        let target_elapsed = Duration::from_secs((_second + 1) as u64);
        if elapsed < target_elapsed {
            thread::sleep(target_elapsed - elapsed);
        }
    }

    println!("Stress test complete. Final balances:");
    for (user, bal) in blockchain.ledger.all_balances_sorted() {
        println!("{}: {}", user, bal);
    }
}