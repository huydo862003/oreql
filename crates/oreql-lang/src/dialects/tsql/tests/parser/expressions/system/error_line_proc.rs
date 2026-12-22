use super::*;

#[test]
fn tsql__system__error_line__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_LINE()",
    r#"(CallExpression
  (Identifier "ERROR_LINE")
  (LParen "(")
  (RParen ")"))"#
  );
}
