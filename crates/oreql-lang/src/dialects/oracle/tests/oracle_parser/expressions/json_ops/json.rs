use super::*;

#[test]
fn oracle__json__json_value__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_VALUE(doc, '$.name')",
    r#"(FunctionCall
  (Identifier "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}
