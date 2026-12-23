use super::*;

#[test]
fn oracle__arithmetic__addition__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__arithmetic__subtraction__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__arithmetic__multiplication__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__arithmetic__division__should_parse() {
  assert_expression!(
    OracleDialect,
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
fn oracle__arithmetic__unary_minus__should_parse() {
  assert_expression!(
    OracleDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

#[test]
fn oracle__arithmetic_precedence__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "a + b * c - d / e",
    r#"(BinaryExpression
  (BinaryExpression
    (KeywordA "a")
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
