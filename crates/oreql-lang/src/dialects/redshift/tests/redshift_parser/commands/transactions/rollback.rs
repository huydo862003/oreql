use super::*;

#[test]
fn redshift__transaction__rollback__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

#[test]
fn redshift__transaction__rollback_work__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ROLLBACK WORK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}

#[test]
fn redshift__transaction__rollback_transaction__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ROLLBACK TRANSACTION",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn redshift__transaction__abort__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ABORT",
    r#"(RollbackStatement
  (KeywordAbort "ABORT"))"#
  );
}

#[test]
fn redshift__transaction__rollback_to_savepoint__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
