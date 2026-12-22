use super::*;

#[test]
fn duckdb__load__spatial__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD spatial",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (Identifier "spatial"))"#
  );
}

#[test]
fn duckdb__load__json__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD json",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordJson "json"))"#
  );
}

#[test]
fn duckdb__load__extension_string__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD 'httpfs'",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (StringLiteral
    (Whitespace " ")
    (String "'httpfs'")))"#
  );
}
