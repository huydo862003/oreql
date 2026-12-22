use super::*;

/// Snowflake RLIKE regex match
#[test]
fn snowflake__expr__operators__rlike__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "email RLIKE '^[a-z]+'",
    r#"(RlikeExpression
  (Identifier "email")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]+'")))"#
  );
}
