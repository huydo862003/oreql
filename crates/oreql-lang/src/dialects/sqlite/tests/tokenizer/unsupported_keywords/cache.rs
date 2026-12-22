use super::*;

/// CACHE is not a SQLite keyword: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__cache__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "CACHE",
    r#"(Identifier "CACHE")
(Eof "")"#
  );
}
