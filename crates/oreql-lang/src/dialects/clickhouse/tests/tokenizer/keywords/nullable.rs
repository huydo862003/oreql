use super::*;

#[test]
fn clickhouse__tokenizer__nullable__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "Nullable",
    r#"(KeywordNullable "Nullable")
(Eof "")"#
  );
}
