use super::*;

/// ANALYZE collects statistics about all tables
#[test]
fn analyze_all() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}

/// ANALYZE with a table name collects statistics for one table
#[test]
fn analyze_table() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
