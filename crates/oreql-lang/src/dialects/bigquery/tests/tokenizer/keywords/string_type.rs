use super::*;

#[test]
fn bigquery__tokenizer__string_type__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "STRING",
    r#"(KeywordString "STRING")
(Eof "")"#
  );
}
