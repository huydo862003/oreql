use super::*;

/// Tests that a line comment followed by content is tokenized correctly
#[test]
fn postgres__tokenizer__line_comment__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "-- line comment\n42",
    r#"(LineComment "-- line comment")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

/// Tests that a block comment followed by content is tokenized correctly
#[test]
fn postgres__tokenizer__block_comment__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "/* block */ 42",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(Number "42")
(Eof "")"#
  );
}

/// Tests that a nested block comment is tokenized as a single token
#[test]
fn postgres__tokenizer__nested_block_comment__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "/* outer /* inner */ outer */",
    r#"(BlockComment "/* outer /* inner */ outer */")
(Eof "")"#
  );
}
