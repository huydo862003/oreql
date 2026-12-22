use super::*;

#[test]
fn bigquery__tokenizer__cluster_by__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "CLUSTER BY",
    r#"(KeywordClusterBy "CLUSTER BY")
(Eof "")"#
  );
}
