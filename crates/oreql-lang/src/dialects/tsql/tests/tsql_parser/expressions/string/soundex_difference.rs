use super::*;

#[test]
fn tsql__expressions__soundex__should_parse() {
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

#[test]
fn tsql__expressions__difference__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DIFFERENCE('Smith', 'Smythe')",
    r#"(CallExpression
  (Identifier "DIFFERENCE")
  (LParen "(")
  (StringLiteral
    (String "'Smith'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Smythe'"))
  (RParen ")"))"#
  );
}
