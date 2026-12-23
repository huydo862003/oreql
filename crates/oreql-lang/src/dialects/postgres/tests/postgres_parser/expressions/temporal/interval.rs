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

#[test]
fn postgres__current_timestamp__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CURRENT_TIMESTAMP",
    r#"(CallExpression
  (KeywordCurrentTimestamp "CURRENT_TIMESTAMP"))"#
  );
}

#[test]
fn postgres__now__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NOW()",
    r#"(CallExpression
  (Identifier "NOW")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__current_date__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn postgres__current_time__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}
