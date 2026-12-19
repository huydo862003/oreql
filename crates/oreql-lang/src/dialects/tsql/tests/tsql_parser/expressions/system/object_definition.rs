use super::*;

#[test]
fn tsql__expressions__object_definition__should_parse() {
  assert_expression!(
    TsqlDialect,
    "OBJECT_DEFINITION(OBJECT_ID('dbo.v'))",
    r#"(CallExpression
  (Identifier "OBJECT_DEFINITION")
  (LParen "(")
  (CallExpression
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
    r#"(CallExpression
  (Identifier "OBJECT_SCHEMA_NAME")
  (LParen "(")
  (NumberLiteral
    (Number "123"))
  (RParen ")"))"#
  );
}
