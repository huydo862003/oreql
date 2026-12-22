use super::*;

/// CLUSTER BY is a BigQuery-specific table clause: in PostgreSQL, CLUSTER is a keyword and BY is a separate token
#[test]
fn postgres__tokenizer__unsupported_keywords__cluster_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "CLUSTER BY",
    r#"(KeywordCluster "CLUSTER")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
