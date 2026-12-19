use super::*;

use crate::types::OreqlDiagnosticKind;

/// Number literal
#[test]
fn base__literals__number_literal__should_parse() {
  assert_expression!(
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/// String literal
#[test]
fn base__literals__string_literal__should_parse() {
  assert_expression!(
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

/// Boolean and null literals
#[test]
fn base__literals__boolean_and_null_literals__should_parse() {
  assert_expression!(
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
  assert_expression!(
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

/// INTERVAL literal
#[test]
fn base__literals__interval_literal__should_parse() {
  assert_expression!(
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

/// INTERVAL with quoted string containing unit
#[test]
fn base__literals__interval_string_day__should_parse() {
  assert_expression!(
    "INTERVAL '1 day'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 day'")))"#
  );
}

/// INTERVAL with quoted months string
#[test]
fn base__literals__interval_string_months__should_parse() {
  assert_expression!(
    "INTERVAL '3 months'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'3 months'")))"#
  );
}

/// DATE literal
#[test]
fn base__literals__date_literal__should_parse() {
  assert_expression!(
    "DATE '2024-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01'")))"#
  );
}

/// DATE without string literal emits a diagnostic
#[test]
fn base__literals__date_missing_string__should_parse() {
  assert_expression!(
    "DATE 42",
    r#"(DateLiteral
  (KeywordDate "DATE"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken {
      expected: "string literal"
    }]
  );
}
