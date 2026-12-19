use super::*;

#[test]
fn tsql__expressions__scope_identity__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SCOPE_IDENTITY()",
    r#"(CallExpression
  (Identifier "SCOPE_IDENTITY")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__newid__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEWID()",
    r#"(CallExpression
  (Identifier "NEWID")
  (LParen "(")
  (RParen ")"))"#
  );
}
