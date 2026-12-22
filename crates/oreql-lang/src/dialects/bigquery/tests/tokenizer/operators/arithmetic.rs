use super::*;

#[test]
fn bigquery__tokenizer__operators__arithmetic__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "+ - * / %",
    r#"(Plus "+")
(Whitespace " ")
(Minus "-")
(Whitespace " ")
(Star "*")
(Whitespace " ")
(Slash "/")
(Whitespace " ")
(Percent "%")
(Eof "")"#
  );
}
