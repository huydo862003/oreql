use super::*;

#[test]
fn duckdb__tokenizer__comments__inline__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "-- hello",
    r#"(LineComment "-- hello")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__comments__block__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "/* hello */",
    r#"(BlockComment "/* hello */")
(Eof "")"#
  );
}
