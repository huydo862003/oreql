use super::*;

#[test]
fn bigquery__tokenizer__operators__bitwise__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "& | ^ ~",
    r#"(Amp "&")
(Whitespace " ")
(Pipe "|")
(Whitespace " ")
(Caret "^")
(Whitespace " ")
(Tilde "~")
(Eof "")"#
  );
}
