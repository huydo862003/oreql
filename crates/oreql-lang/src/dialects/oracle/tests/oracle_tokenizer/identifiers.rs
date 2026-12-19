use super::*;

#[test]
fn oracle__tokenizer__unquoted_identifier__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "my_table",
    r#"(Identifier "my_table")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__double_quoted_identifier__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "\"My Table\"",
    r#"(Identifier "\"My Table\"")
(Eof "")"#
  );
}
