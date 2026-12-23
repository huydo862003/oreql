use super::*;

/// Tests that a line comment followed by content is tokenized correctly
#[test]
fn sqlite__line_comment__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "-- line comment\n42",
    r#"(LineComment "-- line comment")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

/// Tests that a block comment followed by content is tokenized correctly
#[test]
fn sqlite__block_comment__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "/* block */ 42",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(Number "42")
(Eof "")"#
  );
}
