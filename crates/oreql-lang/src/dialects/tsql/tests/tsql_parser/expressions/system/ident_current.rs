use super::*;

#[test]
fn tsql__expressions__ident_current__should_parse() {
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
fn tsql__expressions__ident_seed__should_parse() {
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
