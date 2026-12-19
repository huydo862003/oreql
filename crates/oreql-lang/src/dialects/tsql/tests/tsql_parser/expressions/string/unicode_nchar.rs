use super::*;

#[test]
fn tsql__expressions__unicode__should_parse() {
  assert_expression!(
    TsqlDialect,
    "UNICODE(N'A')",
    r#"(FunctionCall
  (Identifier "UNICODE")
  (LParen "(")
  (StringLiteral
    (String "N'A'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__nchar__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NCHAR(65)",
    r#"(FunctionCall
  (KeywordNchar "NCHAR")
  (LParen "(")
  (NumberLiteral
    (Number "65"))
  (RParen ")"))"#
  );
}
