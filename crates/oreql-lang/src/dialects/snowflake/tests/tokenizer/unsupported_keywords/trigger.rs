use super::*;

/// TRIGGER has no parser support in Snowflake: it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
