use super::*;

/// DuckDB dollar-quoted string (heredoc) tokenizes as HeredocString
#[test]
fn duckdb__tokenizer__strings__dollar_quoted__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "$$hello$$",
    r#"(HeredocString "$$hello$$")
(Eof "")"#
  );
}

/// DuckDB single-quoted string tokenizes as String
#[test]
fn duckdb__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    DuckdbDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
