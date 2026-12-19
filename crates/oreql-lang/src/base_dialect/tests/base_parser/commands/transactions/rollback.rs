use super::*;

#[test]
fn base__transactions__with_rollback__should_parse() {
  assert_tree!(
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}
