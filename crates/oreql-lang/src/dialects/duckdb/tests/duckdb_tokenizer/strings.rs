use super::*;

#[test]
fn duckdb__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "'hello world'",
    r#"(String "'hello world'")
(Eof "")"#
  );
}

#[test]
fn duckdb__tokenizer__strings__dollar_quoted__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "$$hello$$",
    r#"(HeredocString "$$hello$$")
(Eof "")"#
  );
}
