use super::*;

/// Snowflake `SYSTEM$TYPEOF(expr)`: returns a string describing the data type of a value
/// The `$` is part of the identifier name in Snowflake
#[test]
fn snowflake__expr__system_typeof__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "SYSTEM$TYPEOF(col)",
    r#"(CallExpression
  (Identifier "SYSTEM$TYPEOF")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
