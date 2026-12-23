use super::*;

/// SAVEPOINT creates a named savepoint
#[test]
fn mysql__savepoint__with_name__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// RELEASE SAVEPOINT removes a named savepoint
#[test]
fn mysql__savepoint__release__should_parse() {
  assert_tree!(
    MysqlDialect,
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// ROLLBACK TO SAVEPOINT
#[test]
fn mysql__savepoint__rollback_to__should_parse() {
  assert_tree!(
    MysqlDialect,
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
