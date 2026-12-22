use super::*;

#[test]
fn tsql__system__ident_current__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IDENT_CURRENT('orders')",
    r#"(CallExpression
  (Identifier "IDENT_CURRENT")
  (LParen "(")
  (StringLiteral
    (String "'orders'"))
  (RParen ")"))"#
  );
}
