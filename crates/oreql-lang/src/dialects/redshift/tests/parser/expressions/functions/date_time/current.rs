use super::*;

#[test]
fn redshift__getdate__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "GETDATE()",
    r#"(CallExpression
  (Identifier "GETDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__sysdate__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "SYSDATE",
    r#"(Identifier "SYSDATE")"#
  );
}
