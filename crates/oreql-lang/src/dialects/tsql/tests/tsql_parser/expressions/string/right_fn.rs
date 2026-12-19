use super::*;

#[test]
fn tsql__expressions__right__should_parse() {
  assert_expression!(
    TsqlDialect,
    "RIGHT('hello', 2)",
    r#"(CallExpression
  (KeywordRight "RIGHT")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}
