use super::*;

#[test]
fn oracle__tokenizer__integer_and_decimal__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "42 3.14 1e5",
    r#"(Number "42")
(Whitespace " ")
(Number "3.14")
(Whitespace " ")
(Number "1e5")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__binary_float_and_double_suffix__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "1.5f 2.5d",
    r#"(Number "1.5f")
(Whitespace " ")
(Number "2.5d")
(Eof "")"#
  );
}
