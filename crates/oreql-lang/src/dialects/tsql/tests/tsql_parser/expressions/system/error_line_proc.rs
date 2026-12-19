use super::*;

#[test]
fn tsql__expressions__error_line__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_LINE()",
    r#"(FunctionCall
  (Identifier "ERROR_LINE")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__error_procedure__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_PROCEDURE()",
    r#"(FunctionCall
  (Identifier "ERROR_PROCEDURE")
  (LParen "(")
  (RParen ")"))"#
  );
}
