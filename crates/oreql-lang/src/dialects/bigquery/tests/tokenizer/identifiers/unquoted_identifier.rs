use super::*;

#[test]
fn bigquery__tokenizer__unquoted_identifier__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "my_table",
    r#"(Identifier "my_table")
(Eof "")"#
  );
}
