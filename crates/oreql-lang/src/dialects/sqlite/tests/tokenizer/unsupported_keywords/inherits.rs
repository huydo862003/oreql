use super::*;

/// INHERITS is a PostgreSQL-specific keyword for table inheritance - SQLite tokenizes it as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__inherits__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "INHERITS",
    r#"(Identifier "INHERITS")
(Eof "")"#
  );
}
