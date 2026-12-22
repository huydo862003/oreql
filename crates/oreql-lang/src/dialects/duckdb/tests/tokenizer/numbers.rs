use super::*;

#[test]
fn duckdb__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "42",
    r#"(Number "42")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__numbers__decimal__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "3.14",
    r#"(Number "3.14")
(Eof "")"#
  );
}
