use super::*;

#[test]
fn trino__tokenizer__row__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "ROW",
    r#"(KeywordRow "ROW")
(Eof "")"#
  );
}
