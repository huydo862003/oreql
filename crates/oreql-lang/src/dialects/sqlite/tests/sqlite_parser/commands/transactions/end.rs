use super::*;

/// END TRANSACTION is an alias for COMMIT
#[test]
fn sqlite__commit_statement__with_end_as_alias__should_parse() {
  assert_tree!(
    SqliteDialect,
    "END TRANSACTION",
    r#"(CommitStatement
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}
