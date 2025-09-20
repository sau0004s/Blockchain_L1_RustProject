// test.rs
use my_blockchain_lib::{Blockchain, Transaction};

fn main() {
    let mut my_blockchain = Blockchain::new();

    println!("Adding transactions...");
    my_blockchain.add_transaction(Transaction::new("Alice", "Bob", 10));
    my_blockchain.add_transaction(Transaction::new("Bob", "Charlie", 20));

    println!("Mining block...");
    my_blockchain.mine_pending_transactions("Miner1");

    println!("Adding more transactions...");
    my_blockchain.add_transaction(Transaction::new("Charlie", "Dave", 30));

    println!("Mining block...");
    my_blockchain.mine_pending_transactions("Miner2");

    println!("Blockchain validity: {}", my_blockchain.is_chain_valid());
    println!("{}", my_blockchain);
}
