use super::*;

#[test]
fn tsql__system__host_id__should_parse() {
  assert_expression!(
    TsqlDialect,
    "HOST_ID()",
    r#"(CallExpression
  (Identifier "HOST_ID")
  (LParen "(")
  (RParen ")"))"#
  );
}
