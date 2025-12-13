pub mod payments;

#[derive(Debug)]
pub enum PaymentError {
    InvalidAmount,
    // Future errors like InsufficientFunds, NetworkError, etc., could be added here
}
