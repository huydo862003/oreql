use super::*;

/// Snowflake ILIKE case-insensitive match (Snowflake-specific keyword in tokenizer)
#[test]
fn snowflake__expr__operators__ilike__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "name ILIKE '%alice%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%alice%'")))"#
  );
}
