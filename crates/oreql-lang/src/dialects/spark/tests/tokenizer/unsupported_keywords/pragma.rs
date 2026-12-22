use super::*;

/// PRAGMA is a SQLite-specific keyword: in Spark it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
