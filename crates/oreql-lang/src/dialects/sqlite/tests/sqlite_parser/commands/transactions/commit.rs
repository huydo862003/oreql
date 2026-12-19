use super::*;

/// COMMIT without keyword ends a transaction
#[test]
fn sqlite__commit_statement__without_transaction_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

/// COMMIT TRANSACTION absorbs the optional TRANSACTION keyword
#[test]
fn sqlite__commit_statement__with_transaction_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "COMMIT TRANSACTION",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
