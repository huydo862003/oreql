use super::*;

/// Basic path: $.store
#[test]
fn postgres__jsonpath__parse_basic__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$.store",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathKey
    (Dot ".")
    (Identifier "store")))"#
  );
}

/// Nested path: $.store.book[0].author
#[test]
fn postgres__jsonpath__parse_nested__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$.a.b",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathKey
    (Dot ".")
    (Identifier "a"))
  (JsonPathKey
    (Dot ".")
    (Identifier "b")))"#
  );
}

/// Wildcard: $[*]
#[test]
fn postgres__jsonpath__parse_wildcard__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$[*]",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathWildcard
    (LBracket "[")
    (Star "*")
    (RBracket "]")))"#
  );
}

/// Dot wildcard: $.*
#[test]
fn postgres__jsonpath__parse_dot_wildcard__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$.*",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathWildcard
    (Dot ".")
    (Star "*")))"#
  );
}

/// Subscript: $[0]
#[test]
fn postgres__jsonpath__parse_subscript__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$[0]",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathSubscript
    (LBracket "[")
    (Number "0")
    (RBracket "]")))"#
  );
}

/// Slice: $[0:5]
#[test]
fn postgres__jsonpath__parse_slice__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$[0:5]",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathSlice
    (LBracket "[")
    (Number "0")
    (Colon ":")
    (Number "5")
    (RBracket "]")))"#
  );
}

/// Recursive descent: $..name
#[test]
fn postgres__jsonpath__parse_recursive__should_parse() {
  assert_json_path!(
    PostgresDialect,
    "$..name",
    r#"(JsonPathExpression
  (Dollar "$")
  (JsonPathRoot)
  (JsonPathRecursive
    (Dot ".")
    (Dot ".")
    (Identifier "name")))"#
  );
}

/* JSON function tests (SQL-level) */
