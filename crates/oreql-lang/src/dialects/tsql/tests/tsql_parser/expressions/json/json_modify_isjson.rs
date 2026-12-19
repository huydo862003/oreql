use super::*;

#[test]
fn tsql__expressions__json_modify__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_MODIFY(doc, '$.a', 1)",
    r#"(CallExpression
  (Identifier "JSON_MODIFY")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__isjson__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISJSON(doc)",
    r#"(CallExpression
  (Identifier "ISJSON")
  (LParen "(")
  (Identifier "doc")
  (RParen ")"))"#
  );
}
