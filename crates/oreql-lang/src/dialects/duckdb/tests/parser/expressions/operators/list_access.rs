use super::*;

#[test]
fn duckdb__expr__list_access__index__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "arr[1]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list_access__slice__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "arr[1:3]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Colon ":")
  (NumberLiteral
    (Number "3"))
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list_access__slice_open_end__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "arr[2:]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "2"))
  (Colon ":")
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__list_access__slice_open_start__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "arr[:3]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (Colon ":")
  (NumberLiteral
    (Number "3"))
  (RBracket "]"))"#
  );
}

#[test]
fn duckdb__expr__struct_access__dot__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "my_struct.field_name",
    r#"(DotExpression
  (Identifier "my_struct")
  (Dot ".")
  (Identifier "field_name"))"#
  );
}

/// In DuckDB, `->` is the lambda operator, not JSON access
/// DuckDB uses json_extract_string(col, 'key') for JSON extraction
/// The arrow with a string on the right parses as a lambda expression
#[test]
fn duckdb__expr__arrow__parses_as_lambda__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "col->'key'",
    r#"(LambdaExpression
  (Identifier "col")
  (Arrow "->")
  (StringLiteral
    (String "'key'")))"#
  );
}
