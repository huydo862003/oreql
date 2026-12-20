use super::*;

/// ANALYZE TABLE collects statistics for a table
#[test]
fn mysql__analyze__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
