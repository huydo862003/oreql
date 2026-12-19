use super::*;

/// Tests that a single-quoted string is tokenized as String
#[test]
fn postgres__tokenizer__single_quoted__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Tests that escaped single quotes within a string are handled
#[test]
fn postgres__tokenizer__escaped_single_quote__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

/// Tests that an empty single-quoted string is tokenized as String
#[test]
fn postgres__tokenizer__empty_string__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "''",
    r#"(String "''")
(Eof "")"#
  );
}
