use super::*;

#[test]
fn tsql__expression__addition__should_parse() {
  assert_expression!(
    TsqlDialect,
    "1 + 2",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "1"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}

#[test]
fn tsql__expression__subtraction__should_parse() {
  assert_expression!(
    TsqlDialect,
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

#[test]
fn tsql__expression__multiplication__should_parse() {
  assert_expression!(
    TsqlDialect,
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
fn tsql__expression__division__should_parse() {
  assert_expression!(
    TsqlDialect,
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

#[test]
fn tsql__arithmetic_precedence__should_parse() {
  assert_expression!(
    TsqlDialect,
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
