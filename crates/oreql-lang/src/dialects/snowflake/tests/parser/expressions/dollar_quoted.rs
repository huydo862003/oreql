use super::*;

/// Snowflake `$$...$$` dollar-quoted string literal in an expression
#[test]
fn snowflake__expr__dollar_quoted_string__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "$$hello world$$",
    r#"(StringLiteral
  (HeredocString "$$hello world$$"))"#
  );
}
