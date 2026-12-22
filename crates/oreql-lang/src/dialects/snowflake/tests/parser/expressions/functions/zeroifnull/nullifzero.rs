use super::*;

/// Snowflake `NULLIFZERO(x)` converts 0 to NULL
#[test]
fn snowflake__expr__nullifzero__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "NULLIFZERO(price)",
    r#"(CallExpression
  (Identifier "NULLIFZERO")
  (LParen "(")
  (Identifier "price")
  (RParen ")"))"#
  );
}
