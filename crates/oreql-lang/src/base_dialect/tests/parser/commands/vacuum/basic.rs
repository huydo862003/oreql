use super::*;

#[test]
fn base__vacuum__basic__should_parse() {
  assert_tree!(
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

#[test]
fn base__vacuum__with_table__should_parse() {
  assert_tree!(
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn base__analyze__no_table__should_parse() {
  assert_tree!(
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}
