use super::*;

/// Snowflake :: type cast chained twice
#[test]
fn snowflake__type_cast__chained__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "x::TEXT::INTEGER",
    r#"(TypeCastExpression
  (TypeCastExpression
    (Identifier "x")
    (DColon "::")
    (DataType
      (KeywordText "TEXT")))
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}
