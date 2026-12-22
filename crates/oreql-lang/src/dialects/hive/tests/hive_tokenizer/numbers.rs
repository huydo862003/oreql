use super::*;

#[test]
fn hive__tokenizer__integer__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__decimal__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__scientific_notation__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "1e10",
    r#"(Number "1e10")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__negative_integer__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "-42",
    r#"(Minus "-")
(Number "42")
(Eof "")"#
  );
}
