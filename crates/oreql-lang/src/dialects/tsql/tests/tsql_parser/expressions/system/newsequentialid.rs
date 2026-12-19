use super::*;

#[test]
fn tsql__expressions__newsequentialid__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEWSEQUENTIALID()",
    r#"(FunctionCall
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
    r#"(FunctionCall
  (Identifier "SYSDATETIMEOFFSET")
  (LParen "(")
  (RParen ")"))"#
  );
}
