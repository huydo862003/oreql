use super::*;

#[test]
fn duckdb__rollback__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}
