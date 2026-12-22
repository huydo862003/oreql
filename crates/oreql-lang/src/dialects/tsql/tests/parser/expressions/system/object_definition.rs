use super::*;

#[test]
fn tsql__object_definition__basic__should_parse() {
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
