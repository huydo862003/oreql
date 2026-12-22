use super::*;

/// Snowflake `OBJECT_CONSTRUCT('key', val)` to build a JSON object
#[test]
fn snowflake__expr__object_construct__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "OBJECT_CONSTRUCT('k', v)",
    r#"(CallExpression
  (Identifier "OBJECT_CONSTRUCT")
  (LParen "(")
  (StringLiteral
    (String "'k'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "v")
  (RParen ")"))"#
  );
}
