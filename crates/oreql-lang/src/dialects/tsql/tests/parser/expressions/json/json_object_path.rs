use super::*;

#[test]
fn tsql__json_object__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_OBJECT('id': id, 'name': name)",
    r#"(CallExpression
  (KeywordJsonObject "JSON_OBJECT")
  (LParen "(")
  (StringLiteral
    (String "'id'"))
  (Colon ":")
  (Whitespace " ")
  (Identifier "id")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (Colon ":")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")"))"#
  );
}
