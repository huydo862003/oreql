use super::*;

#[test]
fn redshift__transaction__commit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

#[test]
fn redshift__transaction__commit_work__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "COMMIT WORK",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}

#[test]
fn redshift__transaction__end__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "END",
    r#"(CommitStatement
  (KeywordEnd "END"))"#
  );
}
