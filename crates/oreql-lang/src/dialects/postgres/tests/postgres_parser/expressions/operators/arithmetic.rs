use super::*;

/// Basic addition
#[test]
fn postgres__arithmetic__addition__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// Subtraction
#[test]
fn postgres__arithmetic__subtraction__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// Multiplication
#[test]
fn postgres__arithmetic__multiplication__should_parse() {
  assert_expression!(
    PostgresDialect,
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

/// Division
#[test]
fn postgres__arithmetic__division__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x / y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Modulo
#[test]
fn postgres__arithmetic__modulo__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x % y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

/// Unary negation
#[test]
fn postgres__arithmetic__unary_negation__should_parse() {
  assert_expression!(
    PostgresDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

#[test]
fn postgres__arithmetic_precedence__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "a + b * c - d / e",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (Whitespace " ")
      (Identifier "c")))
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "d")
    (Operator
      (Whitespace " ")
      (Slash "/"))
    (Whitespace " ")
    (Identifier "e")))"#
  );
}
