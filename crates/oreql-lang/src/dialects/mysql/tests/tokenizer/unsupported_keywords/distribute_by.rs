use super::*;

/// DISTRIBUTE BY is a Hive/Spark-specific clause: in MySQL it tokenizes as separate tokens
#[test]
fn mysql__tokenizer__unsupported_keywords__distribute_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "DISTRIBUTE BY",
    r#"(Identifier "DISTRIBUTE")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
