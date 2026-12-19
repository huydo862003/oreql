use super::*;

/// ROLLBACK statement
#[test]
fn postgres__transactions__rollback__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

/// ROLLBACK TO SAVEPOINT statement
#[test]
fn postgres__transactions__rollback_to_savepoint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ROLLBACK TO SAVEPOINT s",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
