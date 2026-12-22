use super::*;

#[test]
fn duckdb__begin__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

#[test]
fn duckdb__begin__transaction__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "BEGIN TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
