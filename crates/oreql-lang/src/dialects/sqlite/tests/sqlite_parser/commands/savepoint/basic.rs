use super::*;

/// SAVEPOINT creates a named savepoint
#[test]
fn sqlite__savepoint_statement__with_name__should_parse() {
  assert_tree!(
    SqliteDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// RELEASE SAVEPOINT with SAVEPOINT keyword removes a named savepoint
#[test]
fn sqlite__release_savepoint_statement__with_savepoint_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// RELEASE without SAVEPOINT keyword also removes a named savepoint
#[test]
fn sqlite__release_savepoint_statement__without_savepoint_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "RELEASE sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
