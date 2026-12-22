use super::*;

/// SORT BY is a Hive/Spark-specific clause: in SQLite it tokenizes as separate Identifiers
#[test]
fn sqlite__tokenizer__unsupported_keywords__sort_by__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "SORT BY",
    r#"(Identifier "SORT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
