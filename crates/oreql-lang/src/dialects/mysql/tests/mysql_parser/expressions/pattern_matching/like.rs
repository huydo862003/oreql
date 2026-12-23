use super::*;

/// LIKE expression
#[test]
fn mysql__like__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

/// NOT LIKE expression
#[test]
fn mysql__like__not_like__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a NOT LIKE 'bar%'",
    r#"(LikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'bar%'")))"#
  );
}

#[test]
fn mysql__like_escape__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
