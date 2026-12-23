use super::*;

#[test]
fn duckdb__load__extension__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "LOAD httpfs",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (Identifier "httpfs"))"#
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
