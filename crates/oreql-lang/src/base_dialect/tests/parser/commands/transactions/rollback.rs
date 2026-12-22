use super::*;

#[test]
fn base__rollback__and_chain__should_parse() {
  assert_tree!(
    "ROLLBACK AND CHAIN",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordAnd "AND")
  (Whitespace " ")
  (KeywordChain "CHAIN"))"#
  );
}

#[test]
fn base__rollback__and_no_chain__should_parse() {
  assert_tree!(
    "ROLLBACK AND NO CHAIN",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordAnd "AND")
  (Whitespace " ")
  (KeywordNo "NO")
  (Whitespace " ")
  (KeywordChain "CHAIN"))"#
  );
}

#[test]
fn base__rollback__release__should_parse() {
  assert_tree!(
    "ROLLBACK RELEASE",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordRelease "RELEASE"))"#
  );
}

#[test]
fn base__transactions__with_rollback__should_parse() {
  assert_tree!(
    "ROLLBACK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK"))"#
  );
}

#[test]
fn base__transactions__rollback_to_savepoint__should_parse() {
  assert_tree!(
    "ROLLBACK TO SAVEPOINT sp1",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (RollbackToClause
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordSavepoint "SAVEPOINT")
    (Whitespace " ")
    (Identifier "sp1")))"#
  );
}

#[test]
fn base__rollback__other__should_parse() {
  assert_tree!(
    "ROLLBACK WORK",
    r#"(RollbackStatement
  (KeywordRollback "ROLLBACK")
  (Whitespace " ")
  (KeywordWork "WORK"))"#
  );
}
