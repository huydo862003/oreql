use super::*;

/// JSON_EXTRACT function with path
#[test]
fn mysql__json__json_extract__should_parse() {
  assert_expression!(
    MysqlDialect,
    "JSON_EXTRACT(doc, '$.name')",
    r#"(CallExpression
  (Identifier "JSON_EXTRACT")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// JSON_VALUE function
#[test]
fn mysql__json__json_value__should_parse() {
  assert_expression!(
    MysqlDialect,
    "JSON_VALUE(doc, '$.price')",
    r#"(CallExpression
  (Identifier "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.price'"))
  (RParen ")"))"#
  );
}

/// JSON_SET function
#[test]
fn mysql__json__json_set__should_parse() {
  assert_expression!(
    MysqlDialect,
    "JSON_SET(doc, '$.name', 'new')",
    r#"(CallExpression
  (Identifier "JSON_SET")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'new'"))
  (RParen ")"))"#
  );
}
