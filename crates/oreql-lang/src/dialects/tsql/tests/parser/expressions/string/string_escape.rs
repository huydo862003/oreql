use super::*;

#[test]
fn tsql__string__string_escape__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STRING_ESCAPE(col, 'json')",
    r#"(CallExpression
  (Identifier "STRING_ESCAPE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'json'"))
  (RParen ")"))"#
  );
}
