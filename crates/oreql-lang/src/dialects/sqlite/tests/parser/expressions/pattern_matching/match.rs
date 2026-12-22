use super::*;

/// MATCH pattern matching operator
#[test]
fn sqlite__match_operator__basic__should_parse() {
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
fn sqlite__regexp_operator__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x REGEXP 'pattern'",
    r#"(RlikeExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

#[test]
fn sqlite__match__glob__should_parse() {
  assert_expression!(
    SqliteDialect,
    "name GLOB '*.txt'",
    r#"(GlobExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*.txt'")))"#
  );
}
