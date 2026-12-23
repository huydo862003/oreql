use super::*;

#[test]
fn tsql__translate__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "TRANSLATE('abc', 'ab', '12')",
    r#"(CallExpression
  (Identifier "TRANSLATE")
  (LParen "(")
  (StringLiteral
    (String "'abc'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'ab'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'12'"))
  (RParen ")"))"#
  );
}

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
