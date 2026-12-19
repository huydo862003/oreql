use super::*;

/// Tests that an integer is tokenized as Number
#[test]
fn postgres__tokenizer__integer__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

/// Tests that a decimal number is tokenized as Number
#[test]
fn postgres__tokenizer__decimal__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}

/// Tests that scientific notation is tokenized as Number
#[test]
fn postgres__tokenizer__scientific_notation__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "1e10",
    r#"(Number "1e10")
(Eof "")"#
  );
}

/// Tests that a negative exponent in scientific notation is tokenized as Number
#[test]
fn postgres__tokenizer__scientific_notation_negative_exponent__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "1.5e-3",
    r#"(Number "1.5e-3")
(Eof "")"#
  );
}
