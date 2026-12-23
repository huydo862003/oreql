use super::*;

#[test]
fn oracle__transaction__rollback__should_parse() {
  assert_tree!(
    OracleDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}
