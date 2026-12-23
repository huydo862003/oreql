use super::*;

#[test]
fn tsql__ident_current__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IDENT_CURRENT('dbo.t')",
    r#"(CallExpression
  (Identifier "IDENT_CURRENT")
  (LParen "(")
  (StringLiteral
    (String "'dbo.t'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__ident_seed__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "IDENT_SEED('dbo.t')",
    r#"(CallExpression
  (Identifier "IDENT_SEED")
  (LParen "(")
  (StringLiteral
    (String "'dbo.t'"))
  (RParen ")"))"#
  );
}
