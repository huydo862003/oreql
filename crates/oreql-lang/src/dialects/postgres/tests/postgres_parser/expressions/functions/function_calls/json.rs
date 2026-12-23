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
fn postgres__json_build_array__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "JSON_BUILD_ARRAY(1, 2, 3)",
    r#"(CallExpression
  (Identifier "JSON_BUILD_ARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}
