use super::*;

#[test]
fn snowflake__tokenizer__variant__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "VARIANT",
    r#"(KeywordVariant "VARIANT")
(Eof "")"#
  );
}
