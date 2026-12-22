use super::*;

/// Snowflake `ZEROIFNULL(x)` converts NULL to 0
#[test]
fn snowflake__expr__zeroifnull__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "ZEROIFNULL(price)",
    r#"(CallExpression
  (Identifier "ZEROIFNULL")
  (LParen "(")
  (Identifier "price")
  (RParen ")"))"#
  );
}
