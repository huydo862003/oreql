use super::*;

#[test]
fn oracle__tokenizer__line_comment__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "-- comment\nSELECT",
    r#"(LineComment "-- comment")
(Newline "\n")
(KeywordSelect "SELECT")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__block_comment__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "/* block */ SELECT",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(KeywordSelect "SELECT")
(Eof "")"#
  );
}
