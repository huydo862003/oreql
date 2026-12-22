use super::*;

/// Snowflake `PARSE_JSON(str)` to parse a JSON string
#[test]
fn snowflake__expr__parse_json__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "PARSE_JSON(col)",
    r#"(CallExpression
  (Identifier "PARSE_JSON")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
