use super::*;

#[test]
fn bigquery__tokenizer__qualify__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "QUALIFY",
    r#"(KeywordQualify "QUALIFY")
(Eof "")"#
  );
}
