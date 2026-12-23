use super::*;

#[test]
fn hive__interval__basic__should_parse() {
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
fn hive__date_literal__basic__should_parse() {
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
fn hive__timestamp_literal__basic__should_parse() {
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

#[test]
fn hive__current_timestamp__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn hive__number_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

#[test]
fn hive__string_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

#[test]
fn hive__boolean_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
}
