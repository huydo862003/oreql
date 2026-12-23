use super::*;

/// Tests that a line comment followed by content is tokenized correctly
#[test]
fn mysql__line_comment__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "-- line comment\n42",
    r#"(LineComment "-- line comment")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

/// Tests that a block comment followed by content is tokenized correctly
#[test]
fn mysql__block_comment__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "/* block */ 42",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(Number "42")
(Eof "")"#
  );
}

/// Tests that a hash inline comment followed by content is tokenized correctly
#[test]
fn mysql__hash_comment__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "# hash comment\n42",
    r##"(LineComment "# hash comment")
(Newline "\n")
(Number "42")
(Eof "")"##
  );
}
