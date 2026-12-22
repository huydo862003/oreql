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

/// MySQL JSON_UNQUOTE(JSON_EXTRACT(col, path)): extract JSON value as unquoted string
#[test]
fn mysql__expr__json_unquote_extract__should_parse() {
  assert_expression!(
    MysqlDialect,
    "JSON_UNQUOTE(JSON_EXTRACT(col, '$.key'))",
    r#"(CallExpression
  (Identifier "JSON_UNQUOTE")
  (LParen "(")
  (CallExpression
    (Identifier "JSON_EXTRACT")
    (LParen "(")
    (Identifier "col")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'$.key'"))
    (RParen ")"))
  (RParen ")"))"#
  );
}
