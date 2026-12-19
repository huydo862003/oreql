use super::*;

#[test]
fn tsql__expressions__host_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "HOST_ID()",
    r#"(CallExpression
  (Identifier "HOST_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__suser_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUSER_ID()",
    r#"(CallExpression
  (Identifier "SUSER_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}
