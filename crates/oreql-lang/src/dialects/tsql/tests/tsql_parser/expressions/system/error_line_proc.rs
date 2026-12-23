use super::*;

#[test]
fn tsql__error_line__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_LINE()",
    r#"(CallExpression
  (Identifier "ERROR_LINE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__error_procedure__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_PROCEDURE()",
    r#"(CallExpression
  (Identifier "ERROR_PROCEDURE")
  (LParen "(")
  (RParen ")"))"#
  );
}
