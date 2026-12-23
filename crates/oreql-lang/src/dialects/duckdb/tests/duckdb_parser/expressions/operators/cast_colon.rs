use super::*;

#[test]
fn duckdb__expr__cast_colon__integer__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "expr::INTEGER",
    r#"(TypeCastExpression
  (Identifier "expr")
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}

#[test]
fn duckdb__expr__cast_colon__varchar__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "42::VARCHAR",
    r#"(TypeCastExpression
  (NumberLiteral
    (Number "42"))
  (DColon "::")
  (DataType
    (KeywordVarchar "VARCHAR")))"#
  );
}

#[test]
fn duckdb__expr__cast_colon__chained__should_parse() {
  assert_expression!(
    DuckdbDialect,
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

#[test]
fn duckdb__expr__cast_colon__list_type__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
