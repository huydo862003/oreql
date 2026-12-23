use super::*;

#[test]
fn duckdb__reset__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "RESET threads",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (Identifier "threads"))"#
  );
}
