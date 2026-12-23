use super::*;

#[test]
fn tsql__unicode__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "UNICODE(N'A')",
    r#"(CallExpression
  (Identifier "UNICODE")
  (LParen "(")
  (StringLiteral
    (String "N'A'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__nchar__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NCHAR(65)",
    r#"(CallExpression
  (KeywordNchar "NCHAR")
  (LParen "(")
  (NumberLiteral
    (Number "65"))
  (RParen ")"))"#
  );
}
