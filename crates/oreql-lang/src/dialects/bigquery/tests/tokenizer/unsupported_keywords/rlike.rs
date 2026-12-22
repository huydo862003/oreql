use super::*;

/// RLIKE is a MySQL/Databricks regex operator: in BigQuery it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
