use super::*;

#[test]
fn tsql__host_id__basic__should_parse() {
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
fn tsql__suser_id__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUSER_ID()",
    r#"(CallExpression
  (Identifier "SUSER_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}
