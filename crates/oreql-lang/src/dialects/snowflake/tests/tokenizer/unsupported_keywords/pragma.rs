use super::*;

/// PRAGMA is a sqlite-only keyword: in Snowflake it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__pragma__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "PRAGMA",
    r#"(Identifier "PRAGMA")
(Eof "")"#
  );
}
