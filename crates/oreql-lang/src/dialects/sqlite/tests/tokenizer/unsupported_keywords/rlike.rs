use super::*;

/// RLIKE is a MySQL/Snowflake alias for REGEXP - SQLite does not support it
/// In SQLite, RLIKE tokenizes as Identifier
#[test]
fn sqlite__tokenizer__unsupported_keywords__rlike__should_tokenize_as_identifier() {
  assert_token_stream!(
    SqliteDialect,
    "RLIKE",
    r#"(Identifier "RLIKE")
(Eof "")"#
  );
}
