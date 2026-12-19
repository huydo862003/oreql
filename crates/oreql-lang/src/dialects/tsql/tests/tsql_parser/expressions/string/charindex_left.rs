use super::*;

#[test]
fn tsql__expressions__charindex__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CHARINDEX('b', 'abc')",
    r#"(CallExpression
  (Identifier "CHARINDEX")
  (LParen "(")
  (StringLiteral
    (String "'b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'abc'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__left_right__should_parse() {
  assert_expression!(
    TsqlDialect,
    "LEFT('hello', 2)",
    r#"(CallExpression
  (KeywordLeft "LEFT")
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
