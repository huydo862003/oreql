use super::*;

/// Postgres double-quoted identifier preserves case
#[test]
fn postgres__tokenizer__identifiers__double_quoted__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    r#""MyTable""#,
    r#"(Identifier "\"MyTable\"")
(Eof "")"#
  );
}

/// Postgres unquoted identifier
#[test]
fn postgres__tokenizer__identifiers__unquoted__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "my_table",
    r#"(Identifier "my_table")
(Eof "")"#
  );
}
