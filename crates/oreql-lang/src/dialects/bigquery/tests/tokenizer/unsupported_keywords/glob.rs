use super::*;

/// GLOB is a SQLite-specific pattern operator: in BigQuery it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
