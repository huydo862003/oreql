use super::*;

/// LOCK TABLE is not supported in SQLite
#[test]
fn sqlite__lock_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "LOCK TABLE t IN ACCESS SHARE MODE",
    r#"(ErrorNode
  (KeywordLock "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordAccess "ACCESS")
  (Whitespace " ")
  (KeywordShare "SHARE")
  (Whitespace " ")
  (KeywordMode "MODE"))"#
  );
}
