use super::*;

/// COMMIT without keyword ends a transaction
#[test]
fn mysql__commit_statement__without_transaction_keyword__should_parse() {
  assert_tree!(
    MysqlDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

/// COMMIT TRANSACTION absorbs the optional TRANSACTION keyword
#[test]
fn mysql__commit_statement__with_transaction_keyword__should_parse() {
  assert_tree!(
    MysqlDialect,
    "COMMIT TRANSACTION",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
