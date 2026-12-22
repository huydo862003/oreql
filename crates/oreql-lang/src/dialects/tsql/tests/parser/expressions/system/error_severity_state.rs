use super::*;

#[test]
fn tsql__system__error_severity__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_SEVERITY()",
    r#"(CallExpression
  (Identifier "ERROR_SEVERITY")
  (LParen "(")
  (RParen ")"))"#
  );
}
