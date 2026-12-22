use super::*;

/// Oracle JSON_OBJECT simple key-value constructor
#[test]
fn oracle__json_object__simple__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_OBJECT('key' VALUE val)",
    r#"(JsonObjectExpression
  (KeywordJsonObject "JSON_OBJECT")
  (LParen "(")
  (StringLiteral
    (String "'key'"))
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// Oracle JSON_ARRAY array constructor
#[test]
fn oracle__json_array__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_ARRAY(1, 2, 3)",
    r#"(JsonArrayExpression
  (KeywordJsonArray "JSON_ARRAY")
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

/// Oracle JSON_EXISTS path predicate
#[test]
fn oracle__json_exists__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_EXISTS(doc, '$.name')",
    r#"(JsonExistsExpression
  (KeywordJsonExists "JSON_EXISTS")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// Oracle JSON_VALUE scalar path extraction
#[test]
fn oracle__json_value__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_VALUE(doc, '$.name')",
    r#"(JsonValueExpression
  (KeywordJsonValue "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.name'"))
  (RParen ")"))"#
  );
}

/// Oracle JSON_QUERY path extraction returning JSON
#[test]
fn oracle__json_query__should_parse() {
  assert_expression!(
    OracleDialect,
    "JSON_QUERY(doc, '$.arr')",
    r#"(JsonQueryExpression
  (KeywordJsonQuery "JSON_QUERY")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.arr'"))
  (RParen ")"))"#
  );
}
