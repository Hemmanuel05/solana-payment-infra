use crate::PaymentError;

pub struct Payment {
    pub id: String,
    pub amount: u64,
    pub currency: String,
    pub payer: String,
    pub payee: String,
}

impl Payment {
    pub fn new(id: String, amount: u64, currency: String, payer: String, payee: String) -> Self {
        Payment {
            id,
            amount,
            currency,
            payer,
            payee,
        }
    }

    /// Processes the payment, ensuring the amount is valid.
    /// Returns `Ok(())` on success, or `Err(PaymentError)` if validation fails.
    pub fn process(&self) -> Result<(), PaymentError> {
        // Prevent processing payments with zero amount, which could indicate an error or spam.
        if self.amount == 0 {
            return Err(PaymentError::InvalidAmount);
        }

        // In a real application, this would involve interaction with external payment services
        // or blockchain transactions. For now, we simulate the processing.
        println!(
            "Processing payment {} for {} {} from {} to {}",
            self.id,
            self.amount,
            self.currency,
            self.payer,
            self.payee
        );
        Ok(())
    }
}
