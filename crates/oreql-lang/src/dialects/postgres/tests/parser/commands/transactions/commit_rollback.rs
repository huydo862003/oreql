use super::*;

/// COMMIT: ends current transaction
#[test]
fn postgres__commit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

/// ROLLBACK: aborts current transaction
#[test]
fn postgres__rollback__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

/// ROLLBACK TO SAVEPOINT: rolls back to a named savepoint
#[test]
fn postgres__rollback_to_savepoint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ROLLBACK TO SAVEPOINT sp1",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSavepoint "SAVEPOINT")
    (Whitespace " ")
    (Identifier "sp1")))"#
  );
}
