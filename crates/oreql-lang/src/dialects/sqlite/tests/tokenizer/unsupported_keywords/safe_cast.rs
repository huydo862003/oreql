use super::*;

/// SAFE_CAST is not supported in SQLite: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__safe_cast__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "SAFE_CAST",
    r#"(Identifier "SAFE_CAST")
(Eof "")"#
  );
}
