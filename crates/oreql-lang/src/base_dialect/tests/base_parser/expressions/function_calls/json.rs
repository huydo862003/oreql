use super::*;

/// JSON_VALUE - SQL:2023 T821 JSON path value extraction
#[test]
fn base__function_calls__json_value__should_parse() {
  assert_expression!(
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

/// JSON_QUERY - SQL:2023 T822 JSON path query
#[test]
fn base__function_calls__json_query__should_parse() {
  assert_expression!(
    "JSON_QUERY(doc, '$.items')",
    r#"(JsonQueryExpression
  (KeywordJsonQuery "JSON_QUERY")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.items'"))
  (RParen ")"))"#
  );
}

/// JSON_ARRAY - SQL:2023 T823 JSON array constructor
#[test]
fn base__function_calls__json_array__should_parse() {
  assert_expression!(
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

/// JSON_OBJECT - SQL:2023 T824 JSON object constructor (key: value form)
#[test]
fn base__function_calls__json_object__should_parse() {
  assert_expression!(
    "JSON_OBJECT('key': val)",
    r#"(JsonObjectExpression
  (KeywordJsonObject "JSON_OBJECT")
  (LParen "(")
  (StringLiteral
    (String "'key'"))
  (Colon ":")
  (Whitespace " ")
  (Identifier "val")
  (RParen ")"))"#
  );
}

/// JSON_EXISTS - ISO SQL:2023 T821 JSON path existence check
#[test]
fn base__function_calls__json_exists__should_parse() {
  assert_expression!(
    "JSON_EXISTS(doc, '$.items')",
    r#"(JsonExistsExpression
  (KeywordJsonExists "JSON_EXISTS")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.items'"))
  (RParen ")"))"#
  );
}

/// JSON_ARRAY empty - ISO SQL T821 empty array constructor
#[test]
fn base__function_calls__json_array_empty__should_parse() {
  assert_expression!(
    "JSON_ARRAY()",
    r#"(JsonArrayExpression
  (KeywordJsonArray "JSON_ARRAY")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// JSON_OBJECT empty - ISO SQL T821 empty object constructor
#[test]
fn base__function_calls__json_object_empty__should_parse() {
  assert_expression!(
    "JSON_OBJECT()",
    r#"(JsonObjectExpression
  (KeywordJsonObject "JSON_OBJECT")
  (LParen "(")
  (RParen ")"))"#
  );
}

/// JSON_VALUE with RETURNING clause - ISO SQL T821 type-annotated extraction
#[test]
fn base__function_calls__json_value_returning__should_parse() {
  assert_expression!(
    "JSON_VALUE(doc, '$.age' RETURNING INTEGER)",
    r#"(JsonValueExpression
  (KeywordJsonValue "JSON_VALUE")
  (LParen "(")
  (Identifier "doc")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.age'"))
  (Whitespace " ")
  (KeywordReturning "RETURNING")
  (Whitespace " ")
  (KeywordInteger "INTEGER")
  (RParen ")"))"#
  );
}

/// JSON_ARRAY with ABSENT ON NULL - ISO SQL T821 null-handling modifier
#[test]
fn base__function_calls__json_array_absent_on_null__should_parse() {
  assert_expression!(
    "JSON_ARRAY(a, b ABSENT ON NULL)",
    r#"(JsonArrayExpression
  (KeywordJsonArray "JSON_ARRAY")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Whitespace " ")
  (KeywordAbsent "ABSENT")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordNull "NULL")
  (RParen ")"))"#
  );
}

/// JSON_ARRAYAGG - ISO SQL:2023 T821 JSON array aggregate
#[test]
fn base__function_calls__json_arrayagg__should_parse() {
  assert_expression!(
    "JSON_ARRAYAGG(x)",
    r#"(JsonArrayaggExpression
  (KeywordJsonArrayagg "JSON_ARRAYAGG")
  (LParen "(")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// JSON_OBJECTAGG - ISO SQL:2023 T821 JSON object aggregate
#[test]
fn base__function_calls__json_objectagg__should_parse() {
  assert_expression!(
    "JSON_OBJECTAGG('k': v)",
    r#"(JsonObjectaggExpression
  (KeywordJsonObjectagg "JSON_OBJECTAGG")
  (LParen "(")
  (StringLiteral
    (String "'k'"))
  (Colon ":")
  (Whitespace " ")
  (Identifier "v")
  (RParen ")"))"#
  );
}

/// JSON_ARRAYAGG with ORDER BY - ISO SQL T821 ordered aggregate
#[test]
fn base__function_calls__json_arrayagg_order_by__should_parse() {
  assert_expression!(
    "JSON_ARRAYAGG(x ORDER BY x)",
    r#"(JsonArrayaggExpression
  (KeywordJsonArrayagg "JSON_ARRAYAGG")
  (LParen "(")
  (Identifier "x")
  (Whitespace " ")
  (KeywordOrderBy "ORDER BY")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

/// JSON() value constructor - SQL:2023 T801 JSON type constructor
#[test]
fn base__function_calls__json_constructor__should_parse() {
  assert_expression!(
    "JSON('{\"a\":1}')",
    r#"(CallExpression
  (KeywordJson "JSON")
  (LParen "(")
  (StringLiteral
    (String "'{\"a\":1}'"))
  (RParen ")"))"#
  );
}

/// JSON() value constructor with WITH UNIQUE KEYS - SQL:2023 T802
#[test]
fn base__function_calls__json_constructor_with_unique_keys__should_parse() {
  assert_expression!(
    "JSON('{}' WITH UNIQUE KEYS)",
    r#"(CallExpression
  (KeywordJson "JSON")
  (LParen "(")
  (StringLiteral
    (String "'{}'"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordKeys "KEYS")
  (RParen ")"))"#
  );
}

/// JSON_SERIALIZE - SQL:2023 T811: serialize value to JSON text
#[test]
fn base__function_calls__json_serialize__should_parse() {
  assert_expression!(
    "JSON_SERIALIZE(doc)",
    r#"(CallExpression
  (Identifier "JSON_SERIALIZE")
  (LParen "(")
  (Identifier "doc")
  (RParen ")"))"#
  );
}

/// JSON_SCALAR - SQL:2023 T812: lift scalar to JSON value
#[test]
fn base__function_calls__json_scalar__should_parse() {
  assert_expression!(
    "JSON_SCALAR(42)",
    r#"(CallExpression
  (Identifier "JSON_SCALAR")
  (LParen "(")
  (NumberLiteral
    (Number "42"))
  (RParen ")"))"#
  );
}
