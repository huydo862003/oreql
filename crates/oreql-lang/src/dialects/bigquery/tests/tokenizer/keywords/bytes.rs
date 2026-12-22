use super::*;

#[test]
fn bigquery__tokenizer__bytes__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "BYTES",
    r#"(KeywordBytes "BYTES")
(Eof "")"#
  );
}
