use super::*;

/// CLUSTER BY is a BigQuery-specific table clause: in MySQL it tokenizes as separate tokens
#[test]
fn mysql__tokenizer__unsupported_keywords__cluster_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "CLUSTER BY",
    r#"(Identifier "CLUSTER")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
