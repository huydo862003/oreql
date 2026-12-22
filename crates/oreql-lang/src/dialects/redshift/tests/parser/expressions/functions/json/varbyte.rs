use super::*;

#[test]
fn redshift__to_varbyte__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TO_VARBYTE('hello', 'utf-8')",
    r#"(CallExpression
  (Identifier "TO_VARBYTE")
  (LParen "(")
  (StringLiteral
    (String "'hello'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'utf-8'"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__expr__json_parse__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_PARSE('{\"key\": \"val\"}')",
    r#"(CallExpression
  (Identifier "JSON_PARSE")
  (LParen "(")
  (StringLiteral
    (String "'{\"key\": \"val\"}'"))
  (RParen ")"))"#
  );
}
