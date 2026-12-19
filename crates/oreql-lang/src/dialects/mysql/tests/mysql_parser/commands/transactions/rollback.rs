use super::*;

/// ROLLBACK without keyword aborts a transaction
#[test]
fn mysql__rollback_statement__without_transaction_keyword__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

/// ROLLBACK TRANSACTION absorbs the optional TRANSACTION keyword
#[test]
fn mysql__rollback_statement__with_transaction_keyword__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ROLLBACK TRANSACTION",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
