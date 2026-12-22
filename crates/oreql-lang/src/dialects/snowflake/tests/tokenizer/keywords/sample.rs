use super::*;

#[test]
fn snowflake__tokenizer__sample__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "SAMPLE",
    r#"(KeywordSample "SAMPLE")
(Eof "")"#
  );
}
