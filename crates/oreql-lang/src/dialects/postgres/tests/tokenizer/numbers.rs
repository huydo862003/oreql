use super::*;

/// Postgres integer literal
#[test]
fn postgres__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

/// Postgres decimal literal
#[test]
fn postgres__tokenizer__numbers__decimal__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}
