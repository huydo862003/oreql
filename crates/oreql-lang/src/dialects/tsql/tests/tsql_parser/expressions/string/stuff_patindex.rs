use super::*;

#[test]
fn tsql__expressions__stuff__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STUFF('abcdef', 2, 3, 'XYZ')",
    r#"(CallExpression
  (Identifier "STUFF")
  (LParen "(")
  (StringLiteral
    (String "'abcdef'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'XYZ'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__patindex__should_parse() {
  assert_expression!(
    TsqlDialect,
    "PATINDEX('%[0-9]%', code)",
    r#"(CallExpression
  (Identifier "PATINDEX")
  (LParen "(")
  (StringLiteral
    (String "'%[0-9]%'"))
  (Comma ",")
  (Whitespace " ")
  (Identifier "code")
  (RParen ")"))"#
  );
}
