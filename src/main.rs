use solana_payment_infra::payments::Payment;
use solana_payment_infra::PaymentError;

fn main() {
    println!("Solana Payment Infrastructure Example\n");

    // Example 1: Valid payment
    let payment1 = Payment::new(
        "tx_123_abc".to_string(),
        100_000,
        "USD".to_string(),
        "Alice".to_string(),
        "Bob".to_string(),
    );

    println!("Attempting to process valid payment...");
    match payment1.process() {
        Ok(_) => println!("Payment 1 processed successfully."),
        Err(e) => eprintln!("Error processing payment 1: {:?}", e),
    }
    println!("---\n");

    // Example 2: Invalid payment with zero amount
    let payment2 = Payment::new(
        "tx_124_def".to_string(),
        0, // This will trigger the InvalidAmount error
        "USD".to_string(),
        "Charlie".to_string(),
        "David".to_string(),
    );

    println!("Attempting to process invalid payment (zero amount)...");
    match payment2.process() {
        Ok(_) => println!("Payment 2 processed successfully."),
        Err(e) => eprintln!("Error processing payment 2: {:?}", e),
    }
    println!("---\n");

    // Example 3: Another valid payment
    let payment3 = Payment::new(
        "tx_125_ghi".to_string(),
        50_000,
        "EUR".to_string(),
        "Eve".to_string(),
        "Frank".to_string(),
    );

    println!("Attempting to process another valid payment...");
    match payment3.process() {
        Ok(_) => println!("Payment 3 processed successfully."),
        Err(e) => eprintln!("Error processing payment 3: {:?}", e),
    }
}
