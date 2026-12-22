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

#[test]
fn postgres__savepoint__release__should_parse() {
  assert_tree!(
    PostgresDialect,
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
