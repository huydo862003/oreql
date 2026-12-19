use super::*;

#[test]
fn tsql__expressions__abs__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ABS(-5)",
    r#"(CallExpression
  (Identifier "ABS")
  (LParen "(")
  (UnaryExpression
    (Operator
      (Minus "-"))
    (NumberLiteral
      (Number "5")))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__power__should_parse() {
  assert_expression!(
    TsqlDialect,
    "POWER(2, 3)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
