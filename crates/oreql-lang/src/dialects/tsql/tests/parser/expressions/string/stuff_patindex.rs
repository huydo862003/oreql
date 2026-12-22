use super::*;

#[test]
fn tsql__stuff__basic__should_parse() {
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
