use super::*;

#[test]
fn tsql__expressions__error_severity__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_SEVERITY()",
    r#"(CallExpression
  (Identifier "ERROR_SEVERITY")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__error_state__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_STATE()",
    r#"(CallExpression
  (Identifier "ERROR_STATE")
  (LParen "(")
  (RParen ")"))"#
  );
}
