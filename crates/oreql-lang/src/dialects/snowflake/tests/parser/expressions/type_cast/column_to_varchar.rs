use super::*;

/// Snowflake :: type cast operator applied to a column reference
#[test]
fn snowflake__type_cast__column_to_varchar__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "id::VARCHAR",
    r#"(TypeCastExpression
  (Identifier "id")
  (DColon "::")
  (DataType
    (KeywordVarchar "VARCHAR")))"#
  );
}
