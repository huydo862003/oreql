use super::*;

/// DETACH DATABASE disconnects an attached database
#[test]
fn detach_database() {
  assert_tree!(
    SqliteDialect,
    "DETACH DATABASE test_db",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "test_db"))"#
  );
}

/// DETACH without DATABASE keyword disconnects an attached database
#[test]
fn detach_without_database_keyword() {
  assert_tree!(
    SqliteDialect,
    "DETACH test_db",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (Identifier "test_db"))"#
  );
}
