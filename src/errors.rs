use std::fmt::{Display, Formatter, Result as FmtResult};
use std::io;

#[derive(Debug, PartialEq)]
pub enum ValidationFieldsError {
    EmptyRequired,
    UnknownField,
    Duplication,
    InvalidValue(std::num::ParseIntError),
    UnknownTxType,
    UnknownStatus,
    KeyValueError,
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
            Self::KeyValueError => {
                write!(f, "key value error")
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

impl From<io::Error> for ValidationFieldsError {
    fn from(_: io::Error) -> Self {
        Self::KeyValueError
    }
}

#[derive(Debug)]
pub enum WriteError {
    FileNotAllowed(io::Error),
}

impl Display for WriteError {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Self::FileNotAllowed(_) => write!(f, "file is not allowed"),
        }
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WriteError::FileNotAllowed(source) => Some(source),
        }
    }
}

impl From<io::Error> for WriteError {
    fn from(source: io::Error) -> Self {
        Self::FileNotAllowed(source)
    }
}
