use super::*;

/// INDEX has no parser support in Snowflake: it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__index__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "INDEX",
    r#"(Identifier "INDEX")
(Eof "")"#
  );
}
