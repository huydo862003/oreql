use super::*;

#[test]
fn mysql__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn mysql__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
