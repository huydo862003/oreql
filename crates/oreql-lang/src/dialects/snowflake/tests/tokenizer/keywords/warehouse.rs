use super::*;

#[test]
fn snowflake__tokenizer__warehouse__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "WAREHOUSE",
    r#"(KeywordWarehouse "WAREHOUSE")
(Eof "")"#
  );
}
