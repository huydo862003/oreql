use super::*;

#[test]
fn oracle__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__numbers__decimal__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}
