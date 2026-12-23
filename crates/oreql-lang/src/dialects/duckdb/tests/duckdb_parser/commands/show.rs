use super::*;

#[test]
fn duckdb__show__tables__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordTables "TABLES"))"#
  );
}

#[test]
fn duckdb__show__all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SHOW ALL",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}
