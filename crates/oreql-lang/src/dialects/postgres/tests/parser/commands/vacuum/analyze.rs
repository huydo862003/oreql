use super::*;

/// VACUUM ANALYZE: base dialect parses ANALYZE as a table reference
#[test]
fn postgres__vacuum__analyze__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM ANALYZE",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE"))"#
  );
}

#[test]
fn postgres__vacuum__analyze_verbose__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM ANALYZE VERBOSE t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__vacuum__analyze_multi_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM ANALYZE t1, t2",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "t2"))"#
  );
}
