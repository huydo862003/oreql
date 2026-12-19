use super::*;

#[test]
fn tsql__expressions__substring__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUBSTRING(name, 1, 3)",
    r#"(CallExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (SubstringArgumentSpecialForm
    (Identifier "name")
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "3")))
  (RParen ")"))"#
  );
}
