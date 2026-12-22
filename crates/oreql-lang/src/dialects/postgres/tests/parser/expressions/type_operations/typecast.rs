use super::*;

/// Postgres typecast operator :: applied to a column reference
#[test]
fn postgres__typecast__column_to_type__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x::INTEGER",
    r#"(TypeCastExpression
  (Identifier "x")
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}

/// Postgres typecast operator :: applied to a string literal
#[test]
fn postgres__typecast__string_literal_to_type__should_parse() {
  assert_expression!(
    PostgresDialect,
    "'2024-01-01'::DATE",
    r#"(TypeCastExpression
  (StringLiteral
    (String "'2024-01-01'"))
  (DColon "::")
  (DataType
    (KeywordDate "DATE")))"#
  );
}

#[test]
fn postgres__typecast__double_colon_array__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x::INTEGER[]",
    r#"(TypeCastExpression
  (Identifier "x")
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")
    (LBracket "[")
    (RBracket "]")))"#
  );
}
