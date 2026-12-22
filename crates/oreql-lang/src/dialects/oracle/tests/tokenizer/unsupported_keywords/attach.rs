use super::*;

/// ATTACH is a SQLite-specific keyword not in Oracle, tokenizes as Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__attach__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "ATTACH",
    r#"(Identifier "ATTACH")
(Eof "")"#
  );
}
