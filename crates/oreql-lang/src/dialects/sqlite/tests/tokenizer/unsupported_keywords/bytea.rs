use super::*;

/// BYTEA is a PostgreSQL binary type: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__bytea__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "BYTEA",
    r#"(Identifier "BYTEA")
(Eof "")"#
  );
}
