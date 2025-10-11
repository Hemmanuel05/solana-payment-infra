//! Main application entry point for the Solana Payment Infrastructure example.
//! 
//! This module demonstrates how to use the `solana_payment_infra` library 
//! to process a sample payment. It initializes a payment processor and 
//! attempts to send a predefined amount to a mock recipient.

use solana_payment_infra::process_sample_payment;

fn main() {
    println!("\n--- Solana Payment Infrastructure Example ---");
    
    let amount_lamports = 100_000_000; // Example: 0.1 SOL (1 SOL = 1,000,000,000 lamports)
    let recipient_pubkey = "RecipientPublicKeyExample1234567890ABCDEF";

    println!("Attempting to process a payment...");
    println!("  Recipient: {}", recipient_pubkey);
    println!("  Amount   : {} lamports", amount_lamports);

    match process_sample_payment(recipient_pubkey, amount_lamports) {
        Ok(tx_id) => println!("Payment successful! Mock Transaction ID: {}\n", tx_id),
        Err(e) => eprintln!("Payment failed: {}\n", e),
    }

    println!("--- Example Finished ---\n");
}
