use super::*;

#[test]
fn duckdb__tokenizer__numbers__integer__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "42 0 123456",
    r#"(Number "42")
(Whitespace " ")
(Number "0")
(Whitespace " ")
(Number "123456")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__numbers__float__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "3.14 0.5 1e10 2.5e-3",
    r#"(Number "3.14")
(Whitespace " ")
(Number "0.5")
(Whitespace " ")
(Number "1e10")
(Whitespace " ")
(Number "2.5e-3")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__numbers__hex__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "0xFF 0xDEAD",
    r#"(HexString "0xFF")
(Whitespace " ")
(HexString "0xDEAD")
(Eof "")"#
  );
}
