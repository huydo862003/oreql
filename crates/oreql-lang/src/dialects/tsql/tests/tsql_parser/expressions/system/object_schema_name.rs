use super::*;

#[test]
fn tsql__object_name__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_NAME(123)",
    r#"(CallExpression
  (Identifier "OBJECT_NAME")
  (LParen "(")
  (NumberLiteral
    (Number "123"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__schema_name__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SCHEMA_NAME()",
    r#"(CallExpression
  (Identifier "SCHEMA_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
