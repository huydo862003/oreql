use super::*;

#[test]
fn tsql__expressions__degrees__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DEGREES(PI())",
    r#"(CallExpression
  (Identifier "DEGREES")
  (LParen "(")
  (CallExpression
    (Identifier "PI")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__square__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SQUARE(5)",
    r#"(CallExpression
  (Identifier "SQUARE")
  (LParen "(")
  (NumberLiteral
    (Number "5"))
  (RParen ")"))"#
  );
}
