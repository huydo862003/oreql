use super::*;

#[test]
fn tsql__expressions__format_currency__should_parse() {
  assert_expression!(
    TsqlDialect,
    "FORMAT(1234.5, 'C', 'en-US')",
    r#"(CallExpression
  (KeywordFormat "FORMAT")
  (LParen "(")
  (NumberLiteral
    (Number "1234.5"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'C'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'en-US'"))
  (RParen ")"))"#
  );
}
