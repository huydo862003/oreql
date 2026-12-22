use super::*;

#[test]
fn duckdb__vacuum__no_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

#[test]
fn duckdb__analyze__no_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}

#[test]
fn duckdb__vacuum__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__analyze__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn duckdb__vacuum__with_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "VACUUM ANALYZE",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE"))"#
  );
}
