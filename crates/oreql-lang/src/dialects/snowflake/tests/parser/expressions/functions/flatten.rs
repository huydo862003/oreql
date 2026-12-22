use super::*;

/// Snowflake `FLATTEN(INPUT => arr)` table function with named argument
#[test]
fn snowflake__expr__flatten__named_arg__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "FLATTEN(INPUT => arr)",
    r#"(CallExpression
  (Identifier "FLATTEN")
  (LParen "(")
  (LambdaExpression
    (Identifier "INPUT")
    (Whitespace " ")
    (FatArrow "=>")
    (Whitespace " ")
    (Identifier "arr"))
  (RParen ")"))"#
  );
}
