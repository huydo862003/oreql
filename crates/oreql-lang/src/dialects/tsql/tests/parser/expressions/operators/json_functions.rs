use super::*;

/// ISJSON validates if a string contains valid JSON
#[test]
fn tsql__operators__isjson__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISJSON(data)",
    r#"(CallExpression
  (Identifier "ISJSON")
  (LParen "(")
  (KeywordData "data")
  (RParen ")"))"#
  );
}

/// JSON_VALUE extracts a scalar value from a JSON string
#[test]
fn tsql__operators__json_value__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_VALUE(data, '$.name')",
    r#"(JsonValueExpression
  (KeywordJsonValue "JSON_VALUE")
  (LParen "(")
  (KeywordData "data")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// JSON_QUERY extracts an object or array from JSON
#[test]
fn tsql__operators__json_query__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_QUERY(data, '$.address')",
    r#"(JsonQueryExpression
  (KeywordJsonQuery "JSON_QUERY")
  (LParen "(")
  (KeywordData "data")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.address'"))
  (RParen ")"))"#
  );
}

/// JSON_MODIFY updates a value in a JSON string
#[test]
fn tsql__operators__json_modify__should_parse() {
  assert_expression!(
    TsqlDialect,
    "JSON_MODIFY(data, '$.name', 'Alice')",
    r#"(CallExpression
  (Identifier "JSON_MODIFY")
  (LParen "(")
  (KeywordData "data")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'Alice'"))
  (RParen ")"))"#
  );
}
