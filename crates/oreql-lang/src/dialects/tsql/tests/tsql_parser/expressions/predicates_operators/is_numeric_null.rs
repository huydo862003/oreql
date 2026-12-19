use super::*;

#[test]
fn tsql__expressions__isnull__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNULL(a, 0)",
    r#"(FunctionCall
  (KeywordIsnull "ISNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__isnumeric__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNUMERIC('123')",
    r#"(FunctionCall
  (Identifier "ISNUMERIC")
  (LParen "(")
  (StringLiteral
    (String "'123'"))
  (RParen ")"))"#
  );
}
