use super::*;

#[test]
fn hive__array_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "ARRAY(1, 2, 3)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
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

#[test]
fn hive__map_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "MAP('a', 1, 'b', 2)",
    r#"(MapExpression
  (KeywordMap "MAP")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__struct_literal__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "STRUCT(1, 'x')",
    r#"(StructExpression
  (KeywordStruct "STRUCT")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'x'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__get_json_object__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "GET_JSON_OBJECT(col, '$.key')",
    r#"(CallExpression
  (Identifier "GET_JSON_OBJECT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.key'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__json_tuple__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "JSON_TUPLE(col, 'a', 'b')",
    r#"(CallExpression
  (Identifier "JSON_TUPLE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (RParen ")"))"#
  );
}
