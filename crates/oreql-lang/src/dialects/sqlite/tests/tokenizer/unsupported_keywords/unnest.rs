use super::*;

/// UNNEST is not supported in SQLite: it tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__unnest__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "UNNEST",
    r#"(Identifier "UNNEST")
(Eof "")"#
  );
}
