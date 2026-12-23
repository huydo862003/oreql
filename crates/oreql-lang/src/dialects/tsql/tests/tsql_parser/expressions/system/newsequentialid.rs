use super::*;

#[test]
fn tsql__newsequentialid__basic__should_parse() {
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
fn tsql__sysdatetimeoffset__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSDATETIMEOFFSET()",
    r#"(CallExpression
  (Identifier "SYSDATETIMEOFFSET")
  (LParen "(")
  (RParen ")"))"#
  );
}
