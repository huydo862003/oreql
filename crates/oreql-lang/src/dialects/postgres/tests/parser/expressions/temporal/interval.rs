use super::*;

/// INTERVAL with day string literal: produces IntervalLiteral node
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
