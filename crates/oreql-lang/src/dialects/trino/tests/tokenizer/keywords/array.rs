use super::*;

#[test]
fn trino__tokenizer__array__should_tokenize() {
  assert_token_stream!(
    TrinoDialect,
    "ARRAY",
    r#"(KeywordArray "ARRAY")
(Eof "")"#
  );
}
