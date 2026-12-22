use super::*;

/// CLUSTER BY is a Hive/Spark-specific clause: in SQLite it tokenizes as separate Identifiers
#[test]
fn sqlite__tokenizer__unsupported_keywords__cluster_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "CLUSTER BY",
    r#"(Identifier "CLUSTER")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
