use super::*;

/// COMMIT statement
#[test]
fn postgres__transactions__commit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

/// COMMIT TRANSACTION statement
#[test]
fn postgres__transactions__commit_transaction__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMIT TRANSACTION",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

/// COMMIT WORK statement
#[test]
fn postgres__transactions__commit_work__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COMMIT WORK",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
