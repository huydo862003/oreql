use super::*;

#[test]
fn tsql__try_convert__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRY_CONVERT(INT, '123')",
    r#"(CallExpression
  (Identifier "TRY_CONVERT")
  (LParen "(")
  (KeywordInt "INT")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'123'"))
  (RParen ")"))"#
  );
}
