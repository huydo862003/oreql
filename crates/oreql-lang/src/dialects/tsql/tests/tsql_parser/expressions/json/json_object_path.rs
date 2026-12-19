use super::*;

#[test]
fn tsql__expressions__json_path_exists__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_PATH_EXISTS(doc, '$.a.b')",
    r#"(CallExpression
  (Identifier "JSON_PATH_EXISTS")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.a.b'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__json_object__should_parse() {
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
