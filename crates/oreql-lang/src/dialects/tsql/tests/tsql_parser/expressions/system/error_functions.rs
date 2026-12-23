use super::*;

#[test]
fn tsql__error_number__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_NUMBER()",
    r#"(CallExpression
  (Identifier "ERROR_NUMBER")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn tsql__error_message__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_MESSAGE()",
    r#"(CallExpression
  (Identifier "ERROR_MESSAGE")
  (LParen "(")
  (RParen ")"))"#
  );
}
