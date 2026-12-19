use super::*;

#[test]
fn tsql__expressions__newsequentialid__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEWSEQUENTIALID()",
    r#"(CallExpression
  (Identifier "NEWSEQUENTIALID")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__sysdatetimeoffset__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSDATETIMEOFFSET()",
    r#"(CallExpression
  (Identifier "SYSDATETIMEOFFSET")
  (LParen "(")
  (RParen ")"))"#
  );
}
