use super::*;

/// MATCH pattern matching operator
#[test]
fn sqlite__match_operator() {
  assert_expression!(
    SqliteDialect,
    "t1 MATCH 'lorem'",
    r#"(MatchExpression
  (Identifier "t1")
  (Whitespace " ")
  (KeywordMatch "MATCH")
  (StringLiteral
    (Whitespace " ")
    (String "'lorem'")))"#
  );
}

/// REGEXP operator uses RlikeExpression node
#[test]
fn sqlite__regexp_operator() {
  assert_expression!(
    SqliteDialect,
    "x REGEXP 'pattern'",
    r#"(RlikeExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordRlike "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}
