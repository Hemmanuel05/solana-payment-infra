use uuid::Uuid;
use chrono::{DateTime, Utc};

/// Unique identifier for a transaction.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionId(pub String);

impl From<Uuid> for TransactionId {
    fn from(uuid: Uuid) -> Self {
        TransactionId(uuid.to_string())
    }
}

impl From<String> for TransactionId {
    fn from(s: String) -> Self {
        TransactionId(s)
    }
}

impl std::fmt::Display for TransactionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Represents the current status of a payment transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionStatus {
    /// The transaction has been initiated but not yet processed.
    Pending,
    /// The transaction has been successfully processed.
    Completed,
    /// The transaction failed for some reason, with an optional error message.
    Failed(Option<String>),
    /// The transaction was cancelled before completion.
    Cancelled,
}

/// Represents a single financial transaction within the payment system.
#[derive(Debug, Clone)]
pub struct Transaction {
    /// The unique identifier for this transaction.
    pub id: TransactionId,
    /// The ID of the payment associated with this transaction.
    /// Assumes a `PaymentId` struct exists or will exist in `payments` module, represented here as a String.
    pub payment_id: String,
    /// The amount of the transaction.
    /// Using u64 for amounts to avoid floating point issues, assuming smallest currency unit.
    pub amount: u64,
    /// The currency of the transaction (e.g., "USD", "SOL").
    pub currency: String,
    /// The current status of the transaction.
    pub status: TransactionStatus,
    /// Timestamp when the transaction was created.
    pub created_at: DateTime<Utc>,
    /// Timestamp when the transaction was last updated.
    pub updated_at: DateTime<Utc>,
}

impl Transaction {
    /// Creates a new pending transaction.
    pub fn new(payment_id: String, amount: u64, currency: String) -> Self {
        let now = Utc::now();
        Transaction {
            id: Uuid::new_v4().into(),
            payment_id,
            amount,
            currency,
            status: TransactionStatus::Pending,
            created_at: now,
            updated_at: now,
        }
    }

    /// Marks the transaction as completed.
    pub fn complete(&mut self) {
        self.status = TransactionStatus::Completed;
        self.updated_at = Utc::now();
    }

    /// Marks the transaction as failed with an optional reason.
    pub fn fail(&mut self, reason: Option<String>) {
        self.status = TransactionStatus::Failed(reason);
        self.updated_at = Utc::now();
    }

    /// Marks the transaction as cancelled.
    pub fn cancel(&mut self) {
        self.status = TransactionStatus::Cancelled;
        self.updated_at = Utc::now();
    }

    /// Checks if the transaction is in a pending state.
    pub fn is_pending(&self) -> bool {
        self.status == TransactionStatus::Pending
    }

    /// Checks if the transaction is completed.
    pub fn is_completed(&self) -> bool {
        self.status == TransactionStatus::Completed
    }

    /// Checks if the transaction has failed.
    pub fn is_failed(&self) -> bool {
        matches!(self.status, TransactionStatus::Failed(_))
    }

    /// Checks if the transaction is cancelled.
    pub fn is_cancelled(&self) -> bool {
        self.status == TransactionStatus::Cancelled
    }
}
