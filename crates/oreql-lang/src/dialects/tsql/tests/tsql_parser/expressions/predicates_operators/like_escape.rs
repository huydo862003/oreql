use super::*;

#[test]
fn tsql__expressions__like_escape__should_parse() {
  assert_expression!(
    TsqlDialect,
    "name LIKE '%[_]%' ESCAPE '['",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%[_]%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'['")))"#
  );
}
