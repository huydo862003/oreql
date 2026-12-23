use super::*;

#[test]
fn oracle__savepoint__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

#[test]
fn oracle__savepoint__rollback_to__should_parse() {
  assert_tree!(
    OracleDialect,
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
