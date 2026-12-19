use super::*;

#[test]
fn tsql__expressions__object_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_NAME(123)",
    r#"(FunctionCall
  (Identifier "OBJECT_NAME")
  (LParen "(")
  (NumberLiteral
    (Number "123"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__schema_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SCHEMA_NAME()",
    r#"(FunctionCall
  (Identifier "SCHEMA_NAME")
  (LParen "(")
  (RParen ")"))"#
  );
}
