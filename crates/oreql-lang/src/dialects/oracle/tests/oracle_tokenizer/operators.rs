use super::*;

#[test]
fn oracle__tokenizer__concat_and_assignment__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "a || b := c => d",
    r#"(KeywordA "a")
(Whitespace " ")
(DPipe "||")
(Whitespace " ")
(Identifier "b")
(Whitespace " ")
(ColonEq ":=")
(Whitespace " ")
(Identifier "c")
(Whitespace " ")
(FatArrow "=>")
(Whitespace " ")
(Identifier "d")
(Eof "")"#
  );
}
