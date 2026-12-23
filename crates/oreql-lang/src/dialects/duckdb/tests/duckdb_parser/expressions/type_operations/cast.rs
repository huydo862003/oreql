use super::*;

#[test]
fn duckdb__expr__cast__standard__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "CAST(x AS INTEGER)",
    r#"(CallExpression
  (KeywordCast "CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__cast__try_cast__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "TRY_CAST(x AS INTEGER)",
    r#"(CallExpression
  (KeywordTryCast "TRY_CAST")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "x")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__expr__cast__colon_colon__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x::INTEGER",
    r#"(TypeCastExpression
  (Identifier "x")
  (DColon "::")
  (DataType
    (KeywordInteger "INTEGER")))"#
  );
}
