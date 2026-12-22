use super::*;

#[test]
fn hive__expression__interval__should_parse() {
  assert_expression!(
    HiveDialect,
    "INTERVAL '7' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'7'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

#[test]
fn hive__expression__date_literal__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATE '2024-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01'")))"#
  );
}

#[test]
fn hive__expression__timestamp_literal__should_parse() {
  assert_expression!(
    HiveDialect,
    "TIMESTAMP '2024-01-01 00:00:00'",
    r#"(TimestampLiteral
  (KeywordTimestamp "TIMESTAMP")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01 00:00:00'")))"#
  );
}
