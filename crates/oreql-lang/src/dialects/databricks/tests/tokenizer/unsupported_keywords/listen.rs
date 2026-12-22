use super::*;

/// LISTEN is a PostgreSQL-specific keyword: in Databricks it tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__listen__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "LISTEN",
    r#"(Identifier "LISTEN")
(Eof "")"#
  );
}
