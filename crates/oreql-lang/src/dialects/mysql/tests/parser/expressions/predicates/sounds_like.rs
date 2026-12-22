use super::*;

/// MySQL `expr SOUNDS LIKE expr2` soundex comparison
#[test]
fn mysql__expr__sounds_like__should_parse() {
  assert_expression!(
    MysqlDialect,
    "col SOUNDS LIKE col2",
    r#"(BinaryExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordSounds "SOUNDS")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (Whitespace " ")
  (Identifier "col2"))"#
  );
}

/// MySQL `expr SOUNDS LIKE 'literal'` soundex comparison with string literal
#[test]
fn mysql__expr__sounds_like_literal__should_parse() {
  assert_expression!(
    MysqlDialect,
    "name SOUNDS LIKE 'Robert'",
    r#"(BinaryExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordSounds "SOUNDS")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'Robert'")))"#
  );
}
