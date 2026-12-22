use super::*;

/// Snowflake `x::INT` type cast using `::` double-colon operator
#[test]
fn snowflake__expr__double_colon_cast__int__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "price::INT",
    r#"(TypeCastExpression
  (Identifier "price")
  (DColon "::")
  (DataType
    (KeywordInt "INT")))"#
  );
}
