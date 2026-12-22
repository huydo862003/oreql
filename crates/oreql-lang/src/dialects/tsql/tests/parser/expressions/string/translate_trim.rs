use super::*;

#[test]
fn tsql__trim_from__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRIM('x' FROM s)",
    r#"(CallExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (TrimArgumentSpecialForm
    (StringLiteral
      (String "'x'"))
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}
