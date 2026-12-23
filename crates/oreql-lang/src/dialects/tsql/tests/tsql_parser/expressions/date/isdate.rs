use super::*;

#[test]
fn tsql__isdate__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISDATE('2026-12-17')",
    r#"(CallExpression
  (Identifier "ISDATE")
  (LParen "(")
  (StringLiteral
    (String "'2026-12-17'"))
  (RParen ")"))"#
  );
}
