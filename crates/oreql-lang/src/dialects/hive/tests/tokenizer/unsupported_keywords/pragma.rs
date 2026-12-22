use super::*;

/// PRAGMA is a SQLite-specific keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
