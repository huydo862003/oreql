use super::*;

/// TRY_CAST is not a BigQuery keyword - BigQuery uses SAFE_CAST instead
#[test]
fn bigquery__tokenizer__unsupported_keywords__try_cast__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "TRY_CAST",
    r#"(Identifier "TRY_CAST")
(Eof "")"#
  );
}
