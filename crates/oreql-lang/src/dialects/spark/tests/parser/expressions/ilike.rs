use super::*;

/// Spark ILIKE case-insensitive pattern match (Spark 3.3+)
#[test]
fn spark__expressions__ilike__should_parse() {
  assert_expression!(
    SparkDialect,
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
