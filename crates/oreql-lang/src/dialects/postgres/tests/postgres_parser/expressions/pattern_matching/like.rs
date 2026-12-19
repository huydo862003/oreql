use super::*;

/// LIKE pattern match
#[test]
fn postgres__like__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// NOT LIKE negated pattern match
#[test]
fn postgres__like__not_like__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// LIKE with ESCAPE clause
#[test]
fn postgres__like__escape__should_parse() {
  assert_expression!(
    PostgresDialect,
    r#"a LIKE 'foo\%' ESCAPE '\'"#,
    r#"(LikeExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'foo\\%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}
