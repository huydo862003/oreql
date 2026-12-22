use super::*;

/// Snowflake :: type cast applied to a string literal
#[test]
fn snowflake__type_cast__string_to_date__should_parse() {
  assert_expression!(
    SnowflakeDialect,
    "'2024-01-01'::DATE",
    r#"(TypeCastExpression
  (StringLiteral
    (String "'2024-01-01'"))
  (DColon "::")
  (DataType
    (KeywordDate "DATE")))"#
  );
}
