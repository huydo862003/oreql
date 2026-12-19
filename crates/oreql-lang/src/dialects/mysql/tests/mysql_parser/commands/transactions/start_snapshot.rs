use super::*;

#[test]
fn mysql__start_transaction__with_consistent_snapshot__should_parse() {
  assert_tree!(
    MysqlDialect,
    "START TRANSACTION WITH CONSISTENT SNAPSHOT",
    r#"(BeginStatement
  (KeywordStart "START")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordConsistent "CONSISTENT")
  (Whitespace " ")
  (KeywordSnapshot "SNAPSHOT"))"#
  );
}
