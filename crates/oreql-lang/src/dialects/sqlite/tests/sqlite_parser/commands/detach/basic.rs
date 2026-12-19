use super::*;

/// DETACH DATABASE with DATABASE keyword disconnects an attached database
#[test]
fn sqlite__detach_statement__with_database_keyword__should_parse() {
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

/// DETACH without DATABASE keyword also disconnects an attached database
#[test]
fn sqlite__detach_statement__without_database_keyword__should_parse() {
  assert_tree!(
    SqliteDialect,
    "DETACH test_db",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (Identifier "test_db"))"#
  );
}
