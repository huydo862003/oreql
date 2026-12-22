use super::*;

#[test]
fn postgres__json_build_object__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_BUILD_OBJECT('key', 1, 'name', 'Alice')",
    r#"(CallExpression
  (Identifier "JSON_BUILD_OBJECT")
  (LParen "(")
  (StringLiteral
    (String "'key'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'name'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Alice'"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__json__json_object__should_parse() {
  assert_expression!(
    PostgresDialect,
    "json_object('{a}', '{1}')",
    r#"(CallExpression
  (Identifier "json_object")
  (LParen "(")
  (StringLiteral
    (String "'{a}'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'{1}'"))
  (RParen ")"))"#
  );
}
