use super::*;

/// SORT BY is a Hive/Spark-specific clause: in MySQL it tokenizes as separate tokens
#[test]
fn mysql__tokenizer__unsupported_keywords__sort_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "SORT BY",
    r#"(Identifier "SORT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
