use super::*;

/// TRIGGER has no parser support in BigQuery: it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
