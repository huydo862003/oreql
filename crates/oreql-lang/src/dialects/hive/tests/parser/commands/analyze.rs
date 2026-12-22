use super::*;

/// Hive `RELOAD FUNCTION`: reload UDF class loaders
#[test]
fn hive__reload_function__should_parse() {
  assert_tree!(
    HiveDialect,
    "RELOAD FUNCTION",
    r#"(ReloadStatement
  (KeywordReload "RELOAD")
  (Whitespace " ")
  (KeywordFunction "FUNCTION"))"#
  );
}

/// Hive `ANALYZE TABLE t COMPUTE STATISTICS` to collect table statistics
#[test]
fn hive__commands__analyze__compute_statistics__should_parse() {
  assert_tree!(
    HiveDialect,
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
