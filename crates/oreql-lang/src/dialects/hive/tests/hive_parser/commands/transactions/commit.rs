use super::*;

#[test]
fn hive__transactions__commit__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"COMMIT"#,
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

#[test]
fn hive__transactions__commit_transaction__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"COMMIT TRANSACTION"#,
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn hive__transactions__commit_work__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"COMMIT WORK"#,
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
