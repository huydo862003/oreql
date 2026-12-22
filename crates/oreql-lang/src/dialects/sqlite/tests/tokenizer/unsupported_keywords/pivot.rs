use super::*;

/// PIVOT is a SQL Server / T-SQL clause for rotating rows into columns - SQLite does not support it
/// In SQLite, PIVOT tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__pivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "PIVOT",
    r#"(Identifier "PIVOT")
(Eof "")"#
  );
}
