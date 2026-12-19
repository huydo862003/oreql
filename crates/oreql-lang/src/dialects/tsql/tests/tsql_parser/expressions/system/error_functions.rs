use super::*;

#[test]
fn tsql__expressions__error_number__should_parse() {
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
fn tsql__expressions__error_message__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ERROR_MESSAGE()",
    r#"(CallExpression
  (Identifier "ERROR_MESSAGE")
  (LParen "(")
  (RParen ")"))"#
  );
}
