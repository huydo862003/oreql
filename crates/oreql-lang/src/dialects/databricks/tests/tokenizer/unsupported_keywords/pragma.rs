use super::*;

/// PRAGMA is a SQLite-specific keyword: in Databricks it tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
