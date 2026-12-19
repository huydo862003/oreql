use super::*;

#[test]
fn tsql__expressions__contains__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONTAINS(body, 'sql AND server')",
    r#"(CallExpression
  (Identifier "CONTAINS")
  (LParen "(")
  (Identifier "body")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'sql AND server'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__freetext__should_parse() {
  assert_expression!(
    TsqlDialect,
    "FREETEXT(body, 'database')",
    r#"(CallExpression
  (Identifier "FREETEXT")
  (LParen "(")
  (Identifier "body")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'database'"))
  (RParen ")"))"#
  );
}
