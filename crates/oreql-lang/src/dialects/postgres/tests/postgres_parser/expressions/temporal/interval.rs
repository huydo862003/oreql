use super::*;

/// INTERVAL with day string literal - produces IntervalLiteral node
#[test]
fn postgres__interval__day_string__should_parse() {
  assert_expression!(
    PostgresDialect,
    "INTERVAL '1 day'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1 day'")))"#
  );
}

/// INTERVAL with months string literal
#[test]
fn postgres__interval__months_string__should_parse() {
  assert_expression!(
    PostgresDialect,
    "INTERVAL '3 months'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'3 months'")))"#
  );
}

/// INTERVAL with compound time string literal
#[test]
fn postgres__interval__compound_string__should_parse() {
  assert_expression!(
    PostgresDialect,
    "INTERVAL '2 hours 30 minutes'",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'2 hours 30 minutes'")))"#
  );
}
