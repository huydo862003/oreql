use super::*;

/// INTERVAL expression
#[test]
fn mysql__interval__day__should_parse() {
  assert_expression!(
    MysqlDialect,
    "INTERVAL 1 DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

/// INTERVAL in date arithmetic
#[test]
fn mysql__interval__add__should_parse() {
  assert_expression!(
    MysqlDialect,
    "created_at + INTERVAL 7 DAY",
    r#"(BinaryExpression
  (Identifier "created_at")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (IntervalLiteral
    (Whitespace " ")
    (KeywordInterval "INTERVAL")
    (NumberLiteral
      (Whitespace " ")
      (Number "7"))
    (Whitespace " ")
    (Identifier "DAY")))"#
  );
}
