use super::*;

/// ANALYZE without a target collects statistics for all tables
#[test]
fn sqlite__analyze_statement__without_target__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}

/// ANALYZE with an index name collects statistics for that index
#[test]
fn sqlite__analyze_statement__with_index_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE idx_users_email",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "idx_users_email"))"#
  );
}

/// ANALYZE with a table name collects statistics for one table
#[test]
fn sqlite__analyze_statement__with_table_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
