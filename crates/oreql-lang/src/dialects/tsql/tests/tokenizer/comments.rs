use super::*;

#[test]
fn tsql__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
