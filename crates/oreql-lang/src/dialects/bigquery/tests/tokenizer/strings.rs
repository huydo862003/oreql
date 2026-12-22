use super::*;

// BigQuery treats double-quoted values as identifiers, not strings
#[test]
fn bigquery__tokenizer__strings__double_quoted__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "\"hello\"",
    r#"(Identifier "\"hello\"")
(Eof "")"#
  );
}
