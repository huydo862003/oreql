use super::*;

#[test]
fn oracle__like__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "name LIKE '%test%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'")))"#
  );
}

#[test]
fn oracle__like__not_like__should_parse() {
  assert_expression!(
    OracleDialect,
    "s NOT LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "s")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn oracle__like_escape__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "name LIKE '%!_%' ESCAPE '!'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%!_%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'!'")))"#
  );
}
