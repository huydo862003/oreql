use super::*;

/// SAVEPOINT is not supported in BigQuery transactions: it tokenizes as Identifier
#[test]
fn bigquery__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    BigqueryDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
