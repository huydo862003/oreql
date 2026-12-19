use super::*;

#[test]
fn tsql__expressions__sysdatetime__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSDATETIME()",
    r#"(FunctionCall
  (Identifier "SYSDATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__getutcdate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GETUTCDATE()",
    r#"(FunctionCall
  (Identifier "GETUTCDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
