use super::*;

/// Tests that a single-digit positional parameter $1 is tokenized as Parameter
#[test]
fn postgres__tokenizer__single_digit_parameter__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$1",
    r#"(Parameter "$1")
(Eof "")"#
  );
}

/// Tests that a multi-digit positional parameter $123 is tokenized as Parameter
#[test]
fn postgres__tokenizer__multi_digit_parameter__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$123",
    r#"(Parameter "$123")
(Eof "")"#
  );
}

/// Tests that a parameter followed by an operator is tokenized correctly
#[test]
fn postgres__tokenizer__parameter_followed_by_operator__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$1::INT",
    r#"(Parameter "$1")
(DColon "::")
(KeywordInt "INT")
(Eof "")"#
  );
}
