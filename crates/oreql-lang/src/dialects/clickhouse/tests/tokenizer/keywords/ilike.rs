use super::*;

#[test]
fn clickhouse__tokenizer__ilike__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "ILIKE",
    r#"(KeywordIlike "ILIKE")
(Eof "")"#
  );
}
