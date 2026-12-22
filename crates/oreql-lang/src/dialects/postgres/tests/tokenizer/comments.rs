use super::*;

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
