use super::*;

#[test]
fn tsql__expressions__coalesce__should_parse() {
  assert_expression!(
    TsqlDialect,
    "COALESCE(a, b, 0)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__iif__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IIF(a > 0, 1, 0)",
    r#"(CallExpression
  (Identifier "IIF")
  (LParen "(")
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}
