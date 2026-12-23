use super::*;

#[test]
fn redshift__savepoint__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SAVEPOINT sp1",
    r#"(SavepointStatement
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}

#[test]
fn redshift__savepoint__release__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "RELEASE SAVEPOINT sp1",
    r#"(ReleaseSavepointStatement
  (KeywordRelease "RELEASE")
  (Whitespace " ")
  (KeywordSavepoint "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#
  );
}
