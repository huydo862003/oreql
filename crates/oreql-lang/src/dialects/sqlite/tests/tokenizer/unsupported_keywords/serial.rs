use super::*;

/// SERIAL is a PostgreSQL auto-increment type: in SQLite it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__serial__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "SERIAL",
    r#"(Identifier "SERIAL")
(Eof "")"#
  );
}
