use super::*;

/// REGEXP operator
#[test]
fn mysql__regex__regexp__should_parse() {
  assert_expression!(
    MysqlDialect,
    "name REGEXP '^A'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^A'")))"#
  );
}

/// NOT REGEXP
#[test]
fn mysql__regex__not_regexp__should_parse() {
  assert_expression!(
    MysqlDialect,
    "name NOT REGEXP '^A'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^A'")))"#
  );
}

#[test]
fn mysql__regex__rlike__should_parse() {
  assert_expression!(
    MysqlDialect,
    "name RLIKE '^A'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^A'")))"#
  );
}
