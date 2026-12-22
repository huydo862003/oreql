use super::*;

#[test]
fn tsql__system__app_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "APP_NAME()",
    r#"(CallExpression
  (Identifier "APP_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
