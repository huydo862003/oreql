use super::*;

/// Addition operator
#[test]
fn mysql__arithmetic__with_addition__should_parse() {
  assert_expression!(
    MysqlDialect,
    "x + y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Subtraction operator
#[test]
fn mysql__arithmetic__with_subtraction__should_parse() {
  assert_expression!(
    MysqlDialect,
    "x - y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Multiplication operator
#[test]
fn mysql__arithmetic__with_multiplication__should_parse() {
  assert_expression!(
    MysqlDialect,
    "x * y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Star "*"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
