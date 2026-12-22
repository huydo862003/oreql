use super::*;

#[test]
fn tsql__soundex__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SOUNDEX('Smith')",
    r#"(CallExpression
  (Identifier "SOUNDEX")
  (LParen "(")
  (StringLiteral
    (String "'Smith'"))
  (RParen ")"))"#
  );
}
