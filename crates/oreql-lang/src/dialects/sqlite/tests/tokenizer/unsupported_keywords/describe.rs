use super::*;

/// DESCRIBE is not a valid SQLite command: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__describe__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "DESCRIBE",
    r#"(Identifier "DESCRIBE")
(Eof "")"#
  );
}
