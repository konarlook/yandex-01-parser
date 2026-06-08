mod bin_format;
mod csv_format;
mod errors;
mod txt_format;

use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug, Eq, PartialEq)]
pub enum Status {
    Success,
    Failure,
    Pending,
}

#[derive(Debug, Eq, PartialEq)]
pub enum TransactType {
    Deposit,
    Transfer,
    Withdrawal,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Transaction {
    tx_id: u64,
    tx_type: TransactType,
    from_user_id: u64,
    to_user_id: u64,
    amount: i64,
    timestamp: u64,
    status: Status,
    description: String,
}

impl Display for Transaction {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        writeln!(
            f,
            "{}:{}-{} ({})",
            self.timestamp, self.from_user_id, self.to_user_id, self.amount
        )
    }
}
