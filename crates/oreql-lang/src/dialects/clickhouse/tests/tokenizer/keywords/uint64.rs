use super::*;

#[test]
fn clickhouse__tokenizer__uint64__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "UInt64",
    r#"(KeywordUint64 "UInt64")
(Eof "")"#
  );
}
