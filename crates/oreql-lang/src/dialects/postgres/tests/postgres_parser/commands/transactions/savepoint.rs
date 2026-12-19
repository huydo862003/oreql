use super::*;

/// SAVEPOINT statement
#[test]
fn postgres__transactions__savepoint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SAVEPOINT s",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/// RELEASE SAVEPOINT statement
#[test]
fn postgres__transactions__release_savepoint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RELEASE SAVEPOINT s",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
