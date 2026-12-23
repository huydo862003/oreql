use super::*;

#[test]
fn duckdb__set__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SET threads = 4",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "threads")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "4")))"#
  );
}

#[test]
fn duckdb__set__string_value__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SET memory_limit = '1GB'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "memory_limit")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'1GB'")))"#
  );
}
