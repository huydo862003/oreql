use super::*;

/// PRAGMA is a SQLite-specific directive - Oracle tokenizes it as Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
