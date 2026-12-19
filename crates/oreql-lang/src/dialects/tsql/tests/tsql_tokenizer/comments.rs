use super::*;

#[test]
fn tsql__tokenizer__line_and_block_comments__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "-- line\n/* block */ SELECT",
    r#"(LineComment "-- line")
(Newline "\n")
(BlockComment "/* block */")
(Whitespace " ")
(KeywordSelect "SELECT")
(Eof "")"#
  );
}
