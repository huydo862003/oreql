use super::*;

/// CALL is not supported in SQLite: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__call__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "CALL",
    r#"(Identifier "CALL")
(Eof "")"#
  );
}
