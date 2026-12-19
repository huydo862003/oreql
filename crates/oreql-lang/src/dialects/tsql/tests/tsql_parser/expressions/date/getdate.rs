use super::*;

#[test]
fn tsql__expressions__getdate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GETDATE()",
    r#"(CallExpression
  (Identifier "GETDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
