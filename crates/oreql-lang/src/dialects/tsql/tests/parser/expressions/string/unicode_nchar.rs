use super::*;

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
