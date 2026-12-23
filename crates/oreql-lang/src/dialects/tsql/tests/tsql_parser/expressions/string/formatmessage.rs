use super::*;

#[test]
fn tsql__formatmessage__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "FORMATMESSAGE('Error %d: %s', 50001, 'bad')",
    r#"(CallExpression
  (Identifier "FORMATMESSAGE")
  (LParen "(")
  (StringLiteral
    (String "'Error %d: %s'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "50001"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'bad'"))
  (RParen ")"))"#
  );
}
