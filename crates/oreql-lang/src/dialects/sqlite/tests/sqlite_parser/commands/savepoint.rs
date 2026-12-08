use super::*;

/// SAVEPOINT creates a named savepoint
#[test]
fn savepoint() {
  assert_tree!(
    SqliteDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

/// RELEASE SAVEPOINT removes a named savepoint
#[test]
fn release_savepoint() {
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

/// RELEASE without SAVEPOINT keyword also releases a savepoint
#[test]
fn release_without_savepoint_keyword() {
  assert_tree!(
    SqliteDialect,
    "RELEASE sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
