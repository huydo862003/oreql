use super::*;

#[test]
fn oracle__transaction__commit__should_parse() {
  assert_tree!(
    OracleDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}
