use super::*;

#[test]
fn tsql__date__isdate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISDATE('2024-01-01')",
    r#"(CallExpression
  (Identifier "ISDATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (RParen ")"))"#
  );
}
