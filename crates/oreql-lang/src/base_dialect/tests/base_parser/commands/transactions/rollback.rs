use super::*;

#[test]
fn base__transactions__with_rollback__should_parse() {
  assert_tree!(
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

#[test]
fn base__transactions__rollback_to_savepoint__should_parse() {
  assert_tree!(
    "ROLLBACK TO SAVEPOINT sp1",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
