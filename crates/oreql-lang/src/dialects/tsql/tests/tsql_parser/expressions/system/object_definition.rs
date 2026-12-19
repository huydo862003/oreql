use super::*;

#[test]
fn tsql__expressions__object_definition__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_DEFINITION(OBJECT_ID('dbo.v'))",
    r#"(FunctionCall
  (Identifier "OBJECT_DEFINITION")
  (LParen "(")
  (FunctionCall
    (Identifier "OBJECT_ID")
    (LParen "(")
    (StringLiteral
      (String "'dbo.v'"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__object_schema_name__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_SCHEMA_NAME(123)",
    r#"(FunctionCall
  (Identifier "OBJECT_SCHEMA_NAME")
  (LParen "(")
  (NumberLiteral
    (Number "123"))
  (RParen ")"))"#
  );
}
