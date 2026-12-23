use super::*;

#[test]
fn oracle__json__json_value__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_VALUE(doc, '$.name')",
    r#"(JsonValueExpression
  (KeywordJsonValue "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}
