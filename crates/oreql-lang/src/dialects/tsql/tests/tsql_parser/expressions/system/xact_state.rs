use super::*;

#[test]
fn tsql__xact_state__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "XACT_STATE()",
    r#"(CallExpression
  (Identifier "XACT_STATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__original_login__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ORIGINAL_LOGIN()",
    r#"(CallExpression
  (Identifier "ORIGINAL_LOGIN")
  (LParen "(")
  (RParen ")"))"#
  );
}
