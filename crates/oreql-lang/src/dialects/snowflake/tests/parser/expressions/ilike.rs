use super::*;

/// Snowflake ILIKE case-insensitive pattern matching
#[test]
fn snowflake__expr__ilike__basic__should_parse() {
  assert_expression!(
    SnowflakeDialect,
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

/// Snowflake NOT ILIKE negated case-insensitive pattern matching
#[test]
fn snowflake__expr__not_ilike__basic__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "name NOT ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}
