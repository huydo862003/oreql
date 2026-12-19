use super::*;

#[test]
fn oracle__rollback__should_parse() {
  assert_tree!(
    OracleDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}
