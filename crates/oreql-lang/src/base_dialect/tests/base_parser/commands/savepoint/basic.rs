use super::*;

#[test]
fn base__savepoint__with_name__should_parse() {
  assert_tree!(
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

#[test]
fn base__savepoint__with_release__should_parse() {
  assert_tree!(
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
