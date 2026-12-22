use super::*;

/// RLIKE is a MySQL/Databricks regex operator: in Trino it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
