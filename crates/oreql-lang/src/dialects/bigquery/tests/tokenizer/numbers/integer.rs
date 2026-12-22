use super::*;

#[test]
fn bigquery__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}
