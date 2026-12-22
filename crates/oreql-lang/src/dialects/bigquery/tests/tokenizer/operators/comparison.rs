use super::*;

#[test]
fn bigquery__tokenizer__operators__comparison__should_tokenize() {
  assert_token_stream!(
    BigqueryDialect,
    "= <> != < > <= >=",
    r#"(Eq "=")
(Whitespace " ")
(LtGt "<>")
(Whitespace " ")
(Neq "!=")
(Whitespace " ")
(Lt "<")
(Whitespace " ")
(Gt ">")
(Whitespace " ")
(Lte "<=")
(Whitespace " ")
(Gte ">=")
(Eof "")"#
  );
}
