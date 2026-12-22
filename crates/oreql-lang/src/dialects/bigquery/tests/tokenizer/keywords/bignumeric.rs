use super::*;

#[test]
fn bigquery__tokenizer__bignumeric__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "BIGNUMERIC",
    r#"(KeywordBignumeric "BIGNUMERIC")
(Eof "")"#
  );
}
