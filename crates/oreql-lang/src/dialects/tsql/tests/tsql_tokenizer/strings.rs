use super::*;

#[test]
fn tsql__tokenizer__national_char_string__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "N'hello'",
    r#"(String "N'hello'")
(Eof "")"#
  );
}
