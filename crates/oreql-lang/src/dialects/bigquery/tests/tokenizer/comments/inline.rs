use super::*;

#[test]
fn bigquery__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}
