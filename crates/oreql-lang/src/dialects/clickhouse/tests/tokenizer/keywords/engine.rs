use super::*;

#[test]
fn clickhouse__tokenizer__engine__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "ENGINE",
    r#"(KeywordEngine "ENGINE")
(Eof "")"#
  );
}
