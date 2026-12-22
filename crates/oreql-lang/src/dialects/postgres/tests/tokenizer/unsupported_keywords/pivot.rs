use super::*;

/// PIVOT is a SQL Server / T-SQL clause for rotating rows into columns - PostgreSQL does not support it natively
/// In PostgreSQL, PIVOT tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__pivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "PIVOT",
    r#"(Identifier "PIVOT")
(Eof "")"#
  );
}
