use super::*;

/// Spark ANALYZE TABLE to collect table statistics
#[test]
fn spark__commands__analyze__compute_statistics__should_parse() {
  assert_tree!(
    SparkDialect,
    "ANALYZE TABLE t COMPUTE STATISTICS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS"))"#
  );
}

/// Spark ANALYZE TABLE with NOSCAN skips row count statistics
#[test]
fn spark__commands__analyze__noscan__should_parse() {
  assert_tree!(
    SparkDialect,
    "ANALYZE TABLE t COMPUTE STATISTICS NOSCAN",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordCompute "COMPUTE")
  (Whitespace " ")
  (KeywordStatistics "STATISTICS")
  (Whitespace " ")
  (KeywordNoscan "NOSCAN"))"#
  );
}
