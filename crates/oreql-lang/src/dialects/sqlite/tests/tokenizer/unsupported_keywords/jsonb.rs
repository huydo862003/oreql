use super::*;

/// JSONB is a PostgreSQL binary JSON type: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__jsonb__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "JSONB",
    r#"(Identifier "JSONB")
(Eof "")"#
  );
}
