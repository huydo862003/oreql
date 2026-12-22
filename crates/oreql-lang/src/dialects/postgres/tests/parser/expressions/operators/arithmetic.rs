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
