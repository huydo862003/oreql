use super::*;

#[test]
fn duckdb__expr__at_time_zone__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "ts AT TIME ZONE 'UTC'",
    r#"(AtTimeZoneExpression
  (Identifier "ts")
  (Whitespace " ")
  (KeywordAt "AT")
  (Whitespace " ")
  (KeywordTime "TIME")
  (Whitespace " ")
  (KeywordZone "ZONE")
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}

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
      (KeywordInt "INTEGER")))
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
      (KeywordInt "INTEGER")))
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
    (KeywordInt "INTEGER")))"#
  );
}

#[test]
fn duckdb__expr__interval__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "INTERVAL '1' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

#[test]
fn duckdb__expr__interval__numeric__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "INTERVAL 1 YEAR",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (Identifier "YEAR"))"#
  );
}

#[test]
fn duckdb__expr__typed_literal__date__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "DATE '2023-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2023-01-01'")))"#
  );
}

#[test]
fn duckdb__expr__typed_literal__timestamp__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "TIMESTAMP '2024-01-01 00:00:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01 00:00:00'")))"#
  );
}
