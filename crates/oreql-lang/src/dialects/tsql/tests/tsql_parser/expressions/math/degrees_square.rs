use super::*;

#[test]
fn tsql__expressions__degrees__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DEGREES(PI())",
    r#"(FunctionCall
  (Identifier "DEGREES")
  (LParen "(")
  (FunctionCall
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
    r#"(FunctionCall
  (Identifier "SQUARE")
  (LParen "(")
  (NumberLiteral
    (Number "5"))
  (RParen ")"))"#
  );
}
