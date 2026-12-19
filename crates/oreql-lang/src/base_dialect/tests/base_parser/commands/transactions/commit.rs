use super::*;

#[test]
fn base__transactions__with_commit__should_parse() {
  assert_tree!(
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}
