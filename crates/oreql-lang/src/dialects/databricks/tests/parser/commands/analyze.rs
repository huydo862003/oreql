use super::*;

/// Databricks ANALYZE TABLE to collect table statistics
#[test]
fn databricks__commands__analyze__compute_statistics__should_parse() {
  assert_tree!(
    DatabricksDialect,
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

/// Databricks `USE mydb`: switch active catalog or database
#[test]
fn databricks__commands__use__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "USE mydb",
    r#"(UseStatement
  (KeywordUse "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
