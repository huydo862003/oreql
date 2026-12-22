use super::*;

#[test]
fn tsql__system__xact_state__should_parse() {
  assert_expression!(
    TsqlDialect,
    "XACT_STATE()",
    r#"(CallExpression
  (Identifier "XACT_STATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
