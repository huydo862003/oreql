use super::*;

/// Tests that a bare unquoted identifier is tokenized as Identifier
#[test]
fn postgres__tokenizer__unquoted_identifier__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Tests that a double-quoted identifier is tokenized as Identifier
#[test]
fn postgres__tokenizer__double_quoted_identifier__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    r#""quoted""#,
    r#"(Identifier "\"quoted\"")
(Eof "")"#
  );
}

/// Tests that a double-quoted identifier with spaces is tokenized as Identifier
#[test]
fn postgres__tokenizer__double_quoted_with_spaces__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    r#""my column""#,
    r#"(Identifier "\"my column\"")
(Eof "")"#
  );
}
