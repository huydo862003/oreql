use super::*;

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

#[test]
fn duckdb__expr__cast_colon__timestamp__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "'2024-01-01'::TIMESTAMP",
    r#"(TypeCastExpression
  (StringLiteral
    (String "'2024-01-01'"))
  (DColon "::")
  (DataType
    (KeywordTimestamp "TIMESTAMP")))"#
  );
}

/// DuckDB inline anonymous enum cast 'val'::ENUM ('a', 'b', 'c')
#[test]
fn duckdb__inline_enum_cast__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "'red'::ENUM ('red', 'green', 'blue')",
    r#"(TypeCastExpression
  (StringLiteral
    (String "'red'"))
  (DColon "::")
  (DataType
    (KeywordEnum "ENUM")
    (DataTypeParameter
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'red'"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'green'"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'blue'"))
      (RParen ")"))))"#
  );
}
