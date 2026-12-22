use super::*;

#[test]
fn snowflake__tokenizer__clone__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "CLONE",
    r#"(KeywordClone "CLONE")
(Eof "")"#
  );
}
