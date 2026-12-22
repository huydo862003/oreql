use super::*;

/// Spark RLIKE regex match operator (alias for REGEXP)
#[test]
fn spark__expressions__rlike__should_parse() {
  assert_expression!(
    SparkDialect,
    "name RLIKE '[a-z]+'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'[a-z]+'")))"#
  );
}
