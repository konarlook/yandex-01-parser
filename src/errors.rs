use std::fmt::{Display, Formatter, Result as FmtResult};

#[derive(Debug)]
pub enum ValidationFieldsError {
    EmptyRequired,
    UnknownField,
    Duplication,
    InvalidValue(std::num::ParseIntError),
    UnknownTxType,
    UnknownStatus,
}

impl Display for ValidationFieldsError {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Self::EmptyRequired => {
                write!(f, "all fields is required")
            }
            Self::UnknownField => {
                write!(f, "field is not in transaction")
            }
            Self::Duplication => {
                write!(f, "fields is duplicate")
            }
            Self::InvalidValue(_) => {
                write!(f, "field is invalid")
            }
            Self::UnknownTxType => {
                write!(f, "unknown transaction type")
            }
            Self::UnknownStatus => {
                write!(f, "transaction status is unknown")
            }
        }
    }
}

impl std::error::Error for ValidationFieldsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InvalidValue(source) => Some(source),
            _ => None,
        }
    }
}

impl From<std::num::ParseIntError> for ValidationFieldsError {
    fn from(source: std::num::ParseIntError) -> Self {
        Self::InvalidValue(source)
    }
}
