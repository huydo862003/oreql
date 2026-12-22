use super::*;

/// RLIKE is a MySQL/Databricks regex operator - Oracle demotes it to Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
