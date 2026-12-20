use super::*;

/// ANALYZE with a table name collects statistics for one table
#[test]
fn postgres__analyze__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
