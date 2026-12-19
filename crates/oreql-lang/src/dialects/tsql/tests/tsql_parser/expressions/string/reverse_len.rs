use super::*;

#[test]
fn tsql__expressions__reverse__should_parse() {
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
fn tsql__expressions__len__should_parse() {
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
