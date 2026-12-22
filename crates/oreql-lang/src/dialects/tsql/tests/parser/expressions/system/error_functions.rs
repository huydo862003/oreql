use super::*;

#[test]
fn tsql__system__error_number__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_NUMBER()",
    r#"(CallExpression
  (Identifier "ERROR_NUMBER")
  (LParen "(")
  (RParen ")"))"#
  );
}
