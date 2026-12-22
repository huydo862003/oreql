use super::*;

#[test]
fn bigquery__tokenizer__int64__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "INT64",
    r#"(KeywordInt64 "INT64")
(Eof "")"#
  );
}
