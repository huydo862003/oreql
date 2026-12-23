use super::*;

#[test]
fn duckdb__truncate__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
