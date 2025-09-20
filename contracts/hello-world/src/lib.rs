// lib.rs
use sha2::{Sha256, Digest};
use serde::{Serialize, Deserialize};
use serde_json;
use chrono::prelude::*;
use std::fmt;

// --------------------- Transaction ---------------------
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
}

impl Transaction {
    pub fn new(from: &str, to: &str, amount: u64) -> Self {
        Self {
            from: from.to_string(),
            to: to.to_string(),
            amount,
        }
    }
}

// --------------------- Block ---------------------
#[derive(Debug, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: i64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, previous_hash: &str) -> Self {
        let timestamp = Utc::now().timestamp();
        let mut block = Block {
            index,
            timestamp,
            transactions,
            previous_hash: previous_hash.to_string(),
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let data = serde_json::to_string(&self).unwrap();
        let mut hasher = Sha256::new();
        hasher.update(data);
        let result = hasher.finalize();
        hex::encode(result)
    }

    pub fn mine_block(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);
        while &self.hash[..difficulty] != target {
            self.nonce += 1;
            self.hash = self.calculate_hash();
        }
        println!("Block mined: {}", self.hash);
    }
}

// --------------------- Blockchain ---------------------
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: usize,
    pub pending_transactions: Vec<Transaction>,
    pub mining_reward: u64,
}

impl Blockchain {
    pub fn new() -> Self {
        let mut bc = Blockchain {
            chain: vec![],
            difficulty: 3,
            pending_transactions: vec![],
            mining_reward: 50,
        };
        bc.chain.push(Block::new(0, vec![], "0"));
        bc
    }

    pub fn add_transaction(&mut self, tx: Transaction) {
        self.pending_transactions.push(tx);
    }

    pub fn mine_pending_transactions(&mut self, miner_address: &str) {
        let mut block = Block::new(
            self.chain.len() as u64,
            self.pending_transactions.clone(),
            &self.chain.last().unwrap().hash,
        );
        block.mine_block(self.difficulty);

        println!("Rewarding miner {} with {} coins", miner_address, self.mining_reward);
        self.pending_transactions = vec![Transaction::new("system", miner_address, self.mining_reward)];
        self.chain.push(block);
    }

    pub fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.hash != current.calculate_hash() {
                return false;
            }
            if current.previous_hash != previous.hash {
                return false;
            }
        }
        true
    }
}

// --------------------- Display ---------------------
impl fmt::Display for Blockchain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for block in &self.chain {
            writeln!(f, "{:#?}", block)?;
        }
        Ok(())
    }
}
