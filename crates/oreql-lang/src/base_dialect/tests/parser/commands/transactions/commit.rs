use super::*;

#[test]
fn base__commit__and_chain__should_parse() {
  assert_tree!(
    "COMMIT AND CHAIN",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordAnd "AND")
  (Whitespace " ")
  (KeywordChain "CHAIN"))"#
  );
}

#[test]
fn base__commit__and_no_chain__should_parse() {
  assert_tree!(
    "COMMIT AND NO CHAIN",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordAnd "AND")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordChain "CHAIN"))"#
  );
}

#[test]
fn base__commit__release__should_parse() {
  assert_tree!(
    "COMMIT RELEASE",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordRelease "RELEASE"))"#
  );
}

#[test]
fn base__commit__no_release__should_parse() {
  assert_tree!(
    "COMMIT NO RELEASE",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordRelease "RELEASE"))"#
  );
}

#[test]
fn base__transactions__with_commit__should_parse() {
  assert_tree!(
    "COMMIT",
    r#"(CommitStatement
  (KeywordCommit "COMMIT"))"#
  );
}

#[test]
fn base__commit__transaction_keyword__should_parse() {
  assert_tree!(
    "COMMIT TRANSACTION",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION"))"#
  );
}

#[test]
fn base__commit__work__should_parse() {
  assert_tree!(
    "COMMIT WORK",
    r#"(CommitStatement
  (KeywordCommit "COMMIT")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
