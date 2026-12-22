use super::*;

#[test]
fn bigquery__tokenizer__numbers__decimal__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}
