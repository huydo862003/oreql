use super::*;

/// Trino lambda x -> expr form (Trino-specific, not JSON access like postgres)
#[test]
fn trino__type_cast__lambda_expression__should_parse() {
  assert_expression!(
    TrinoDialect,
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
