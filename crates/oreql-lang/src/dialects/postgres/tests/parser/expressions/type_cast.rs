use super::*;

/// Lambda expression: postgres treats `->` as JSON access operator, not lambda
#[test]
fn postgres__type_cast__lambda_expression__should_parse() {
  assert_expression!(
    PostgresDialect,
    "x -> x + 1",
    r#"(JsonAccessExpression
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
