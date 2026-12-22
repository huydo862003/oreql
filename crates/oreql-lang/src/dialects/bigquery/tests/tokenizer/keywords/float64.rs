use super::*;

#[test]
fn bigquery__tokenizer__float64__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "FLOAT64",
    r#"(KeywordFloat64 "FLOAT64")
(Eof "")"#
  );
}
