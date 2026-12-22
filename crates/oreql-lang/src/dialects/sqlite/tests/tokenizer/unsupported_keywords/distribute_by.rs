use super::*;

/// DISTRIBUTE BY is a Hive/Spark-specific clause: in SQLite it tokenizes as separate Identifiers
#[test]
fn sqlite__tokenizer__unsupported_keywords__distribute_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "DISTRIBUTE BY",
    r#"(Identifier "DISTRIBUTE")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
