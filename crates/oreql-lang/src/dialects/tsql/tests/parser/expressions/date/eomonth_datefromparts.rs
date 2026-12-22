use super::*;

#[test]
fn tsql__eomonth__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EOMONTH(GETDATE(), 1)",
    r#"(CallExpression
  (Identifier "EOMONTH")
  (LParen "(")
  (CallExpression
    (Identifier "GETDATE")
    (LParen "(")
    (RParen ")"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}
