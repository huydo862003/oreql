use super::*;

/// Trino TRANSFORM(array, x -> expr) higher-order function with lambda
#[test]
fn trino__expr__transform_lambda__should_parse() {
  assert_expression!(
    TrinoDialect,
    "TRANSFORM(arr, x -> x * 2)",
    r#"(CallExpression
  (Identifier "TRANSFORM")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))))
  (RParen ")"))"#
  );
}
