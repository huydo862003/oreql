use super::*;

/// RELEASE SAVEPOINT is not supported in Snowflake - RELEASE tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
