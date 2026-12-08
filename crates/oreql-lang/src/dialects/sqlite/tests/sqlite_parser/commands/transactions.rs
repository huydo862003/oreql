use super::*;

/// BEGIN starts a transaction
#[test]
fn begin() {
  assert_tree!(
    SqliteDialect,
    "BEGIN",
    r#"(BeginStatement
  (KeywordBegin "BEGIN"))"#
  );
}

/// COMMIT ends a transaction
#[test]
fn commit() {
  assert_tree!(
    SqliteDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

/// ROLLBACK aborts a transaction
#[test]
fn rollback() {
  assert_tree!(
    SqliteDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

/* BEGIN with transaction type */

/// BEGIN DEFERRED TRANSACTION starts a deferred transaction
#[test]
#[ignore]
fn begin_deferred_transaction() {
  assert_tree!(
    SqliteDialect,
    "BEGIN DEFERRED TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordDeferred "DEFERRED")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// BEGIN IMMEDIATE TRANSACTION starts an immediate transaction
#[test]
#[ignore]
fn begin_immediate_transaction() {
  assert_tree!(
    SqliteDialect,
    "BEGIN IMMEDIATE TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordImmediate "IMMEDIATE")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// BEGIN EXCLUSIVE TRANSACTION starts an exclusive transaction
#[test]
#[ignore]
fn begin_exclusive_transaction() {
  assert_tree!(
    SqliteDialect,
    "BEGIN EXCLUSIVE TRANSACTION",
    r#"(BeginStatement
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (Identifier "EXCLUSIVE")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// COMMIT TRANSACTION absorbs the TRANSACTION keyword
#[test]
fn commit_transaction() {
  assert_tree!(
    SqliteDialect,
    "COMMIT TRANSACTION",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// ROLLBACK TRANSACTION absorbs the TRANSACTION keyword
#[test]
fn rollback_transaction() {
  assert_tree!(
    SqliteDialect,
    "ROLLBACK TRANSACTION",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// END TRANSACTION is an alias for COMMIT
#[test]
#[ignore]
fn end_transaction() {
  assert_tree!(
    SqliteDialect,
    "END TRANSACTION",
    r#"(CommitStatement
  (KeywordEnd "END")
  (Whitespace " ")
  (Identifier "TRANSACTION"))"#
  );
}

/// ROLLBACK TO SAVEPOINT rolls back to a named savepoint
#[test]
fn rollback_to_savepoint() {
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
