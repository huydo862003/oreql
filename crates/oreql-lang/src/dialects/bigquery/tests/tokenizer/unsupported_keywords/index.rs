use super::*;

/// INDEX has no parser support in BigQuery: it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__index__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "INDEX",
    r#"(Identifier "INDEX")
(Eof "")"#
  );
}
