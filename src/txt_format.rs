use crate::errors::{ValidationFieldsError, WriteError};
use crate::{Status, TransactType, Transaction};

#[derive(Debug)]
struct YPBankTxtRecord {
    pub transactions: Vec<Transaction>,
}

impl YPBankTxtRecord {
    fn new() -> YPBankTxtRecord {
        YPBankTxtRecord {
            transactions: Vec::new(),
        }
    }
    fn parse_record(block: &[&str]) -> Result<Transaction, ValidationFieldsError> {
        let mut tx_id: Option<u64> = None;
        let mut tx_type: Option<TransactType> = None;
        let mut from_user_id: Option<u64> = None;
        let mut to_user_id: Option<u64> = None;
        let mut amount: Option<i64> = None;
        let mut timestamp: Option<u64> = None;
        let mut status: Option<Status> = None;
        let mut description: Option<String> = None;

        for s in block {
            let (key, value) = s
                .split_once(':')
                .ok_or(ValidationFieldsError::KeyValueError)?;

            match key.trim() {
                "TX_ID" => tx_id = Some(value.trim().parse()?),
                "TX_TYPE" => tx_type = Some(value.trim().parse()?),
                "FROM_USER_ID" => from_user_id = Some(value.trim().parse()?),
                "TO_USER_ID" => to_user_id = Some(value.trim().parse()?),
                "AMOUNT" => amount = Some(value.trim().parse()?),
                "TIMESTAMP" => timestamp = Some(value.trim().parse()?),
                "STATUS" => status = Some(value.trim().parse()?),
                "DESCRIPTION" => {
                    description = Some(
                        value
                            .trim()
                            .trim_start_matches('"')
                            .trim_end_matches('"')
                            .to_string(),
                    )
                }
                _ => return Err(ValidationFieldsError::UnknownField),
            }
        }

        Ok(Transaction {
            tx_id: tx_id.ok_or(ValidationFieldsError::EmptyRequired)?,
            tx_type: tx_type.ok_or(ValidationFieldsError::EmptyRequired)?,
            from_user_id: from_user_id.ok_or(ValidationFieldsError::EmptyRequired)?,
            to_user_id: to_user_id.ok_or(ValidationFieldsError::EmptyRequired)?,
            amount: amount.ok_or(ValidationFieldsError::EmptyRequired)?,
            timestamp: timestamp.ok_or(ValidationFieldsError::EmptyRequired)?,
            status: status.ok_or(ValidationFieldsError::EmptyRequired)?,
            description: description.ok_or(ValidationFieldsError::EmptyRequired)?,
        })
    }

    pub fn from_read<R: std::io::Read>(r: &mut R) -> Result<Self, ValidationFieldsError> {
        let mut data = String::new();
        r.read_to_string(&mut data)?;

        let v: Vec<&str> = data.split("\n\n").filter(|s| !s.is_empty()).collect();

        let mut blocks: Vec<Transaction> = vec![];
        for block in v {
            let s: Vec<&str> = block
                .split('\n')
                .filter(|s| !s.trim_start().starts_with('#'))
                .filter(|s| !s.trim().is_empty())
                .collect::<Vec<&str>>();

            let transact = Self::parse_record(s.as_slice())?;
            blocks.push(transact);
        }

        Ok(YPBankTxtRecord {
            transactions: blocks,
        })
    }

    pub fn write_to<W: std::io::Write>(&mut self, writer: &mut W) -> Result<(), WriteError> {
        for trans in &self.transactions {
            writeln!(writer, "TX_ID: {}", trans.tx_id)?;
            writeln!(writer, "TX_TYPE: {}", trans.tx_type)?;
            writeln!(writer, "FROM_USER_ID: {}", trans.from_user_id)?;
            writeln!(writer, "TO_USER_ID: {}", trans.to_user_id)?;
            writeln!(writer, "AMOUNT: {}", trans.amount)?;
            writeln!(writer, "TIMESTAMP: {}", trans.timestamp)?;
            writeln!(writer, "STATUS: {}", trans.status)?;
            writeln!(writer, r#"DESCRIPTION: "{}""#, trans.description)?;
            writeln!(writer)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;
    use std::io::{BufRead, BufReader, BufWriter, Cursor, Write};

    #[test]
    fn test_happy_path() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100
            STATUS: FAILURE
        "#;

        let test_cursor = Cursor::new(data);

        let mut reader = BufReader::new(test_cursor);
        let result = YPBankTxtRecord::from_read(&mut reader);
        assert!(result.is_ok());

        let tx = &result.unwrap().transactions[0];

        assert_eq!(tx.tx_type, TransactType::Deposit);
        assert_eq!(tx.to_user_id, 9223372036854775807);
        assert_eq!(tx.from_user_id, 0);
        assert_eq!(tx.timestamp, 1633036860000);
        assert_eq!(tx.description, "Record number 1".to_string());
        assert_eq!(tx.tx_id, 1000000000000000);
        assert_eq!(tx.amount, 100);
        assert_eq!(tx.status, Status::Failure);
    }

    #[test]
    fn test_invalid_transaction_empty_field() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID:
            AMOUNT: 100
            STATUS: FAILURE
        "#;

        let test_cursor = Cursor::new(data);

        let mut reader = BufReader::new(test_cursor);
        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(
            result,
            Err(ValidationFieldsError::InvalidValue(_))
        ))
    }

    #[test]
    fn test_lost_transaction_field() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100
            STATUS: FAILURE
        "#;

        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);

        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(result, Err(ValidationFieldsError::EmptyRequired)))
    }

    #[test]
    fn test_invalid_int_parsing() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100rub
            STATUS: FAILURE
        "#;

        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);

        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(
            result,
            Err(ValidationFieldsError::InvalidValue(_))
        ))
    }

    #[test]
    fn test_unknown_field() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100
            STATUS: FAILURE
            TEST: test
        "#;

        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);

        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(result, Err(ValidationFieldsError::UnknownField)))
    }

    #[test]
    fn test_unknown_tx_type() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: TEST
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100
            STATUS: FAILURE
        "#;
        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);

        let result = YPBankTxtRecord::from_read(&mut reader);
        assert!(matches!(result, Err(ValidationFieldsError::UnknownTxType)))
    }

    #[test]
    fn test_unknown_status() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT: 100
            STATUS: WAT
        "#;

        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);
        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(result, Err(ValidationFieldsError::UnknownStatus)))
    }

    #[test]
    fn test_invalid_key_value_struct() {
        let data = r#"
            # Record 1 (DEPOSIT)
            TX_TYPE: DEPOSIT
            TO_USER_ID: 9223372036854775807
            FROM_USER_ID: 0
            TIMESTAMP: 1633036860000
            DESCRIPTION: "Record number 1"
            TX_ID: 1000000000000000
            AMOUNT 100
            STATUS: FAILURE
        "#;

        let test_cursor = Cursor::new(data);
        let mut reader = BufReader::new(test_cursor);
        let result = YPBankTxtRecord::from_read(&mut reader);

        assert!(matches!(result, Err(ValidationFieldsError::KeyValueError)))
    }

    #[test]
    fn test_write_happy_path() {
        let mut yb = YPBankTxtRecord::new();
        yb.transactions.push(Transaction {
            tx_id: 1,
            tx_type: TransactType::Deposit,
            from_user_id: 0,
            to_user_id: 1,
            amount: 100,
            timestamp: 1633036860000,
            status: Status::Success,
            description: "test".to_string(),
        });

        let buffer = Vec::new();
        let mut cursor = Cursor::new(buffer);
        {
            let mut writer = BufWriter::new(&mut cursor);
            yb.write_to(writer.get_mut()).expect("write failed");
            writer.flush().expect("flush failure");
        }

        cursor.set_position(0);
        let mut lines: Vec<String> = BufReader::new(cursor).lines().map(|l| l.unwrap()).collect();
        lines.sort();

        assert_eq!(
            lines,
            vec![
                "",
                "AMOUNT: 100",
                r#"DESCRIPTION: "test""#,
                "FROM_USER_ID: 0",
                "STATUS: SUCCESS",
                "TIMESTAMP: 1633036860000",
                "TO_USER_ID: 1",
                "TX_ID: 1",
                "TX_TYPE: DEPOSIT"
            ]
        );
    }
}
