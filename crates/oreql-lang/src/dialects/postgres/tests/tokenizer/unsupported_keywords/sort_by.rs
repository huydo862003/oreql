use super::*;

/// SORT BY is a Hive/Spark-specific clause: in PostgreSQL it tokenizes as separate tokens
#[test]
fn postgres__tokenizer__unsupported_keywords__sort_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "SORT BY",
    r#"(Identifier "SORT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
