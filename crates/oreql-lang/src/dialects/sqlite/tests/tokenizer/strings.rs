use super::*;

/// SQLite single-quoted string tokenizes as String
#[test]
fn sqlite__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// SQLite hex string with x prefix tokenizes as HexString
#[test]
fn sqlite__tokenizer__strings__hex_string__should_tokenize() {
  assert_token_stream!(
    SqliteDialect,
    "x'1A2B'",
    r#"(HexString "x'1A2B'")
(Eof "")"#
  );
}
