use super::*;

#[test]
fn tsql__string_escape__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STRING_ESCAPE(txt, 'json')",
    r#"(CallExpression
  (Identifier "STRING_ESCAPE")
  (LParen "(")
  (Identifier "txt")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'json'"))
  (RParen ")"))"#
  );
}
