use super::*;

#[test]
fn snowflake__tokenizer__copy__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "COPY",
    r#"(KeywordCopy "COPY")
(Eof "")"#
  );
}
