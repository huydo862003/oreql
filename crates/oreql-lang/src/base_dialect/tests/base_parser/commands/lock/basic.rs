use super::*;

#[test]
fn base__lock__with_table__should_parse() {
  assert_tree!(
    "LOCK TABLE users",
    r#"(LockStatement
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users")))"#
  );
}
