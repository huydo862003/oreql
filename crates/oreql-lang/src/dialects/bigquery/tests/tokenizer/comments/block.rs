use super::*;

#[test]
fn bigquery__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
