use super::*;

#[test]
fn sqlite__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn sqlite__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
