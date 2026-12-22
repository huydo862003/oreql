use super::*;

#[test]
fn tsql__date__sysdatetime__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SYSDATETIME()",
    r#"(CallExpression
  (Identifier "SYSDATETIME")
  (LParen "(")
  (RParen ")"))"#
  );
}
