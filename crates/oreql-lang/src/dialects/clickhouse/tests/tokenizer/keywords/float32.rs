use super::*;

#[test]
fn clickhouse__tokenizer__float32__should_tokenize() {
  assert_token_stream!(
    ClickhouseDialect,
    "Float32",
    r#"(KeywordFloat32 "Float32")
(Eof "")"#
  );
}
