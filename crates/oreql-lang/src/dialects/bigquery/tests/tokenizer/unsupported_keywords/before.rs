use super::*;

/// BEFORE is a trigger keyword - BigQuery does not support DDL triggers, so it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__before__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "BEFORE",
    r#"(Identifier "BEFORE")
(Eof "")"#
  );
}
