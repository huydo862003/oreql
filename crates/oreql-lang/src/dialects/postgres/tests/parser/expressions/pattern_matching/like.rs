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

#[test]
fn postgres__like__escape__should_parse() {
  assert_expression!(
    PostgresDialect,
    "name LIKE 'J%' ESCAPE '\\'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'J%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}
