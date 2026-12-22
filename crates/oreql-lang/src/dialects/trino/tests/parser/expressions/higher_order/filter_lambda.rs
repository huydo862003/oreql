use super::*;

/// Trino FILTER(array, x -> predicate) higher-order function with lambda argument
#[test]
fn trino__expr__filter_lambda__should_parse() {
  assert_expression!(
    TrinoDialect,
    "FILTER(arr, x -> x > 0)",
    r#"(CallExpression
  (KeywordFilter "FILTER")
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
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}
