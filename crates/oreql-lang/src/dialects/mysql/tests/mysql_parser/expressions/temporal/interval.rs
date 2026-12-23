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

#[test]
fn mysql__current_date__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn mysql__current_time__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CURRENT_TIME",
    r#"(CallExpression
  (KeywordCurrentTime "CURRENT_TIME"))"#
  );
}
