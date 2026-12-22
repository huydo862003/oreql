use super::*;

/// Trino REDUCE with multi-param lambda (s, x) -> s + x - TupleExpression as lambda params
#[test]
fn trino__expr__reduce_multi_param_lambda__should_parse() {
  assert_expression!(
    TrinoDialect,
    "REDUCE(arr, 0, (s, x) -> s + x, s -> s)",
    r#"(CallExpression
  (Identifier "REDUCE")
  (LParen "(")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (Comma ",")
  (LambdaExpression
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "s")
      (Comma ",")
      (Whitespace " ")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "s")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "x")))
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "s")
    (Whitespace " ")
    (Arrow "->")
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}
