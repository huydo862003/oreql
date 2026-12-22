use super::*;

/// BIGSERIAL is a PostgreSQL serial type: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__bigserial__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "BIGSERIAL",
    r#"(Identifier "BIGSERIAL")
(Eof "")"#
  );
}
