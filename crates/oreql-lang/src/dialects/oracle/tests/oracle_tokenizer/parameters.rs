use super::*;

#[test]
fn oracle__tokenizer__named_bind_parameter__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    ":user_id",
    r#"(Parameter ":user_id")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__positional_bind_parameter__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    ":1",
    r#"(Parameter ":1")
(Eof "")"#
  );
}
