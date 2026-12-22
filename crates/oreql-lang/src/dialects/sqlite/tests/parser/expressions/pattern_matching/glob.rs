use super::*;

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
