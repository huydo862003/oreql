use super::*;

#[test]
fn tsql__expressions__replace__should_parse() {
  assert_expression!(
    TsqlDialect,
    "REPLACE(s, 'a', 'b')",
    r#"(CallExpression
  (KeywordReplace "REPLACE")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__ltrim_rtrim__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LTRIM(RTRIM(s))",
    r#"(CallExpression
  (Identifier "LTRIM")
  (LParen "(")
  (CallExpression
    (Identifier "RTRIM")
    (LParen "(")
    (Identifier "s")
    (RParen ")"))
  (RParen ")"))"#
  );
}
