//! Main application entry point for the Solana payment infrastructure example.
//! Demonstrates how to use the core payment processing logic.

use solana_payment_infra::payments::{self, PaymentError}; // Explicitly import the module and error type

fn main() {
    println!("\n--- Solana Payment Infrastructure Example ---");

    let valid_amount = 100_000_000; // Example: 0.1 SOL in lamports
    let invalid_amount = 0;        // Example: An invalid amount
    let recipient = "RecipientPublicKeyXYZ1234567890abcdef"; // Placeholder recipient address

    // --- Scenario 1: Process a valid payment ---
    println!("\n[Scenario 1] Attempting to process a valid payment...");
    match payments::process_payment(valid_amount, recipient) {
        Ok(_) => println!("Status: Valid payment processing initiated successfully."),
        Err(e) => eprintln!("Status: Error processing valid payment: {:?}", e),
    }

    // --- Scenario 2: Process an invalid payment (zero amount) ---
    println!("\n[Scenario 2] Attempting to process an invalid payment (amount = 0)...");
    match payments::process_payment(invalid_amount, recipient) {
        Ok(_) => println!("Status: Invalid payment processed successfully (this should not happen!)."),
        Err(PaymentError::InvalidAmount) => {
            println!("Status: Correctly rejected invalid payment due to zero amount.")
        }
        Err(e) => eprintln!("Status: Unexpected error processing invalid payment: {:?}", e),
    }

    println!("\n--- Example Finished ---");
}
