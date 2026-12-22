use super::*;

#[test]
fn bigquery__tokenizer__double_quoted_identifier__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "\"my_column\"",
    r#"(Identifier "\"my_column\"")
(Eof "")"#
  );
}
