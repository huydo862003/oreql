use super::*;

#[test]
fn oracle__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
