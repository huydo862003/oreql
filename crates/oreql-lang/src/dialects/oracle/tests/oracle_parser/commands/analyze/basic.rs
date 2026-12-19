use super::*;

#[test]
fn oracle__analyze_table__compute_statistics__should_parse() {
  assert_tree!(
    OracleDialect,
    "ANALYZE TABLE emp COMPUTE STATISTICS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS"))"#
  );
}
