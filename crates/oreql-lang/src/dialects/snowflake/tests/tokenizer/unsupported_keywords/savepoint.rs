use super::*;

/// SAVEPOINT is not supported in Snowflake: it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
