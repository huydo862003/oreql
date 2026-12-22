use super::*;

/// HSTORE is a PostgreSQL key-value store type: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__hstore__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "HSTORE",
    r#"(Identifier "HSTORE")
(Eof "")"#
  );
}
