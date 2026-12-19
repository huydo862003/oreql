use super::*;

/// Parenthesized expression
#[test]
fn base__grouping__parenthesized_expression__should_parse() {
  assert_expression!(
    "(a + b) * c",
    r#"(BinaryExpression
  (ParenExpression
    (LParen "(")
    (BinaryExpression
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "b"))
    (RParen ")"))
  (Operator
    (Whitespace " ")
    (Star "*"))
  (Whitespace " ")
  (Identifier "c"))"#
  );
}

/// Subscript access
#[test]
fn base__grouping__bracket_expression__should_parse() {
  assert_expression!(
    "arr[0]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "0"))
  (RBracket "]"))"#
  );
}
