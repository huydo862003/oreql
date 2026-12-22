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

#[test]
fn mysql__expression__div_operator__should_parse() {
  assert_expression!(
    MysqlDialect,
    "10 DIV 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "10"))
  (Operator
    (Whitespace " ")
    (KeywordDiv "DIV"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn mysql__expression__mod_operator__should_parse() {
  assert_expression!(
    MysqlDialect,
    "10 MOD 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "10"))
  (Operator
    (Whitespace " ")
    (KeywordMod "MOD"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn mysql__arithmetic_precedence__should_parse() {
  assert_expression!(
    MysqlDialect,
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
