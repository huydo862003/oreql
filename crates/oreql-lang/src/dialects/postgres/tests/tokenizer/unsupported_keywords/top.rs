use super::*;

/// TOP is a SQL Server / T-SQL clause for limiting rows - PostgreSQL uses LIMIT instead
/// In PostgreSQL, TOP tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__top__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "TOP",
    r#"(Identifier "TOP")
(Eof "")"#
  );
}
