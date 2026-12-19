use super::*;

/// VACUUM ANALYZE - base dialect parses ANALYZE as a table reference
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
