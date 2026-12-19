use super::*;

#[test]
fn tsql__expressions__getdate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "GETDATE()",
    r#"(FunctionCall
  (Identifier "GETDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
