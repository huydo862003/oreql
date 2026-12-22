use super::*;

/// BYTEA is a PostgreSQL binary type: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__bytea__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "BYTEA",
    r#"(Identifier "BYTEA")
(Eof "")"#
  );
}
