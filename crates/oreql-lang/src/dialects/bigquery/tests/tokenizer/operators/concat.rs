use super::*;

#[test]
fn bigquery__tokenizer__operators__concat__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}
