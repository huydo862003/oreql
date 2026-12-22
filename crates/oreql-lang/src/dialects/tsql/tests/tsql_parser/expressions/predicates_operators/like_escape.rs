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

#[test]
fn tsql__like__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "name LIKE '%Smith%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%Smith%'")))"#
  );
}

#[test]
fn tsql__like__not_like__should_parse() {
  assert_expression!(
    TsqlDialect,
    "name NOT LIKE '%Smith%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%Smith%'")))"#
  );
}
