use super::*;

/// RELEASE SAVEPOINT is not supported in BigQuery - RELEASE tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
