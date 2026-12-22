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
