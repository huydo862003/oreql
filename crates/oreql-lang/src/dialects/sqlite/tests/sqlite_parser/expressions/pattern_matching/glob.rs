use super::*;

/// GLOB pattern matching expression
#[test]
fn sqlite__glob_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x GLOB '*test*'",
    r#"(GlobExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*test*'")))"#
  );
}

/// REGEXP pattern matching
#[test]
fn sqlite__regexp_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "col REGEXP '^abc'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordRegexp "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^abc'")))"#
  );
}

/// NOT GLOB negation
#[test]
fn sqlite__not_glob_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x NOT GLOB '*test*'",
    r#"(GlobExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*test*'")))"#
  );
}
