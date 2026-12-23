use super::*;

#[test]
fn tsql__getdate__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GETDATE()",
    r#"(CallExpression
  (Identifier "GETDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
