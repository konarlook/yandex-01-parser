mod bin_format;
mod csv_format;
mod errors;
mod txt_format;

use crate::errors::ValidationFieldsError;
use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug, Eq, PartialEq)]
pub enum Status {
    Success,
    Failure,
    Pending,
}

impl std::str::FromStr for Status {
    type Err = ValidationFieldsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "SUCCESS" => Ok(Status::Success),
            "FAILURE" => Ok(Status::Failure),
            "PENDING" => Ok(Status::Pending),
            _ => Err(ValidationFieldsError::UnknownStatus),
        }
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Status::Success => write!(f, "SUCCESS"),
            Status::Failure => write!(f, "FAILURE"),
            Status::Pending => write!(f, "PENDING"),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub enum TransactType {
    Deposit,
    Transfer,
    Withdrawal,
}

impl std::str::FromStr for TransactType {
    type Err = ValidationFieldsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "DEPOSIT" => Ok(TransactType::Deposit),
            "TRANSFER" => Ok(TransactType::Transfer),
            "WITHDRAWAL" => Ok(TransactType::Withdrawal),
            _ => Err(ValidationFieldsError::UnknownTxType),
        }
    }
}

impl Display for TransactType {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            TransactType::Deposit => write!(f, "DEPOSIT"),
            TransactType::Transfer => write!(f, "TRANSFER"),
            TransactType::Withdrawal => write!(f, "WITHDRAWAL"),
        }
    }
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
