use super::*;

/// ROLLBACK without keyword aborts a transaction
#[test]
fn sqlite__rollback_statement__without_transaction_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

/// ROLLBACK TRANSACTION absorbs the optional TRANSACTION keyword
#[test]
fn sqlite__rollback_statement__with_transaction_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "ROLLBACK TRANSACTION",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// ROLLBACK TO SAVEPOINT rolls back to a named savepoint
#[test]
fn sqlite__rollback_statement__with_to_savepoint_clause__should_parse() {
  assert_tree!(
    SqliteDialect,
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
