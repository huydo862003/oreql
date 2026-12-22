use super::*;

#[test]
fn oracle__temporal__interval__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__temporal__date_literal__should_parse() {
  assert_expression!(
    OracleDialect,
    "DATE '2024-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01'")))"#
  );
}

#[test]
fn oracle__temporal__timestamp_literal__should_parse() {
  assert_expression!(
    OracleDialect,
    "TIMESTAMP '2024-01-01 00:00:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01 00:00:00'")))"#
  );
}

/// INTERVAL with TO qualifier (Oracle year-to-month, day-to-second)
#[test]
fn oracle__temporal__interval_year_to_month__should_parse() {
  assert_expression!(
    OracleDialect,
    "INTERVAL '1-2' YEAR TO MONTH",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1-2'"))
  (Whitespace " ")
  (Identifier "YEAR")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "MONTH"))"#
  );
}

#[test]
fn oracle__temporal__interval_day_to_second__should_parse() {
  assert_expression!(
    OracleDialect,
    "INTERVAL '1 2:03:04' DAY TO SECOND",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 2:03:04'"))
  (Whitespace " ")
  (Identifier "DAY")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "SECOND"))"#
  );
}
