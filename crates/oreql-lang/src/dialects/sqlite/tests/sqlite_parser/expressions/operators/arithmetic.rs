use super::*;

/* addition */

/// Addition operator
#[test]
fn sqlite__arithmetic__with_addition__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* subtraction */

/// Subtraction operator
#[test]
fn sqlite__arithmetic__with_subtraction__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* multiplication */

/// Multiplication operator
#[test]
fn sqlite__arithmetic__with_multiplication__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* division */

/// Division operator
#[test]
fn sqlite__arithmetic__with_division__should_parse() {
  assert_expression!(
    SqliteDialect,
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

/* modulo */

/// Modulo operator
#[test]
fn sqlite__arithmetic__with_modulo__should_parse() {
  assert_expression!(
    SqliteDialect,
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

#[test]
fn sqlite__arithmetic_precedence__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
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
