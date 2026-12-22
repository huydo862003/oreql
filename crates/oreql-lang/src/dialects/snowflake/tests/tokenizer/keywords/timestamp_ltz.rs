use super::*;

#[test]
fn snowflake__tokenizer__timestamp_ltz__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "TIMESTAMP_LTZ",
    r#"(KeywordTimestampLtz "TIMESTAMP_LTZ")
(Eof "")"#
  );
}
