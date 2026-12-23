use super::*;

#[test]
fn tsql__reverse__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "REVERSE('abcdef')",
    r#"(CallExpression
  (Identifier "REVERSE")
  (LParen "(")
  (StringLiteral
    (String "'abcdef'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__len__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LEN('hello')",
    r#"(CallExpression
  (Identifier "LEN")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (RParen ")"))"#
  );
}
