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
