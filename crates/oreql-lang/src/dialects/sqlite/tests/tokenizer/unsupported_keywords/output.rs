use super::*;

/// OUTPUT is a SQL Server / T-SQL clause for returning data from DML statements - SQLite does not support it
/// In SQLite, OUTPUT tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__output__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "OUTPUT",
    r#"(Identifier "OUTPUT")
(Eof "")"#
  );
}
