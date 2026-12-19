use super::*;

/// Type cast `::` operator produces TypeCastExpression with DataType on the right
#[test]
fn base__type_cast__type_cast_operator__should_parse() {
  assert_expression!(
    "x::INT",
    r#"(TypeCastExpression
  (Identifier "x")
  (DColon "::")
  (DataType
    (KeywordInt "INT")))"#
  );
}

/// Lambda expression
#[test]
fn base__type_cast__lambda_expression__should_parse() {
  assert_expression!(
    "x -> x + 1",
    r#"(LambdaExpression
  (Identifier "x")
  (Whitespace " ")
  (Arrow "->")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}
