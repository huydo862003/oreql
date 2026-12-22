use super::*;

#[test]
fn duckdb__commit__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}
