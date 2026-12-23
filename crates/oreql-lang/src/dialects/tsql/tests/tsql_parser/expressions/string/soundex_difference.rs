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

#[test]
fn tsql__difference__basic__should_parse() {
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
