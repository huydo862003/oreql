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

#[test]
fn oracle__tokenizer__operators__outer_join__should_tokenize() {
  assert_tree!(
    OracleDialect,
    "a(+) = b",
    r#"(ErrorNode
  (KeywordA "a")
  (OuterJoinPlus "(+)")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn oracle__tokenizer__operators__concat__should_tokenize() {
  assert_tree!(
    OracleDialect,
    "a || b",
    r#"(ErrorNode
  (KeywordA "a")
  (Whitespace " ")
  (DPipe "||")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
