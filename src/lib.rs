//! A library crate for Solana payment infrastructure core logic.
//! 
//! This crate provides foundational structures and functions for handling
//! payment-related operations, designed with best practices in Rust.

pub mod payments;

/// Processes a sample payment using the internal `PaymentProcessor`.
/// 
/// This function acts as a high-level API for initiating a payment.
/// In a real Solana application, this would orchestrate interaction
/// with the Solana runtime, potentially involving RPC calls, transaction
/// signing, and broadcast.
///
/// # Arguments
/// * `recipient_public_key` - A string slice representing the public key of the recipient.
/// * `amount_lamports` - The amount of SOL to send, expressed in lamports.
///
/// # Returns
/// A `Result` which is:
/// - `Ok(String)` containing a mock transaction ID if the payment simulation is successful.
/// - `Err(String)` containing an error message if the payment simulation fails.
pub fn process_sample_payment(recipient_public_key: &str, amount_lamports: u64) -> Result<String, String> {
    let processor = payments::PaymentProcessor::new();
    
    processor.send_payment(recipient_public_key, amount_lamports)
        .map(|_| { 
            // Generate a simple mock transaction ID for demonstration
            format!("MOCK_TX_{}_{}", 
                &recipient_public_key[..std::cmp::min(8, recipient_public_key.len())],
                amount_lamports
            )
        })
        .map_err(|e| format!("Failed to initiate payment: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_sample_payment_success() {
        let recipient = "RecipientTestKey";
        let amount = 1_000_000;
        let result = process_sample_payment(recipient, amount);
        assert!(result.is_ok());
        let tx_id = result.unwrap();
        assert!(tx_id.starts_with("MOCK_TX_Recipient_1000000"));
    }

    #[test]
    fn test_process_sample_payment_invalid_recipient() {
        let recipient = "";
        let amount = 1_000_000;
        let result = process_sample_payment(recipient, amount);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid recipient public key"));
    }

    #[test]
    fn test_process_sample_payment_zero_amount() {
        let recipient = "ValidRecipientKey";
        let amount = 0;
        let result = process_sample_payment(recipient, amount);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Payment amount cannot be zero"));
    }
}
