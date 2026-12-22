use super::*;

#[test]
fn clickhouse__tokenizer__uint8__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "UInt8",
    r#"(KeywordUint8 "UInt8")
(Eof "")"#
  );
}
