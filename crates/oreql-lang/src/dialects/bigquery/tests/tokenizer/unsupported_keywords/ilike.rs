use super::*;

/// ILIKE is a Postgres/DuckDB case-insensitive LIKE operator - BigQuery does not support it
#[test]
fn bigquery__tokenizer__unsupported_keywords__ilike__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "ILIKE",
    r#"(Identifier "ILIKE")
(Eof "")"#
  );
}
