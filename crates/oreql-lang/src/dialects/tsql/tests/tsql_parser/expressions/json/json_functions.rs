use super::*;

#[test]
fn tsql__expressions__json_value__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_VALUE(doc, '$.user.name')",
    r#"(CallExpression
  (Identifier "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.user.name'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__json_query__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_QUERY(doc, '$.items')",
    r#"(CallExpression
  (Identifier "JSON_QUERY")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.items'"))
  (RParen ")"))"#
  );
}
