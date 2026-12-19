use super::*;

/// json_extract function
#[test]
fn sqlite__json__json_extract__should_parse() {
  assert_expression!(
    SqliteDialect,
    "json_extract(doc, '$.name')",
    r#"(CallExpression
  (Identifier "json_extract")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// json_set function
#[test]
fn sqlite__json__json_set__should_parse() {
  assert_expression!(
    SqliteDialect,
    "json_set(doc, '$.name', 'new')",
    r#"(CallExpression
  (Identifier "json_set")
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

/// json_array_length function
#[test]
fn sqlite__json__json_array_length__should_parse() {
  assert_expression!(
    SqliteDialect,
    "json_array_length(doc, '$.items')",
    r#"(CallExpression
  (Identifier "json_array_length")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.items'"))
  (RParen ")"))"#
  );
}
