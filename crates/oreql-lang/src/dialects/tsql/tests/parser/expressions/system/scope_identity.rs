use super::*;

#[test]
fn tsql__system__scope_identity__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SCOPE_IDENTITY()",
    r#"(CallExpression
  (Identifier "SCOPE_IDENTITY")
  (LParen "(")
  (RParen ")"))"#
  );
}
