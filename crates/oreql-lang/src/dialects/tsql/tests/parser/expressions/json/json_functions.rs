use super::*;

#[test]
fn tsql__json_value__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_VALUE(doc, '$.user.name')",
    r#"(JsonValueExpression
  (KeywordJsonValue "JSON_VALUE")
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
fn tsql__json_query__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_QUERY(doc, '$.items')",
    r#"(JsonQueryExpression
  (KeywordJsonQuery "JSON_QUERY")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.items'"))
  (RParen ")"))"#
  );
}
