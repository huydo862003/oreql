use super::*;

/// CREATE DATABASE is not supported in SQLite
#[test]
fn sqlite__create_database_statement__when_used__should_produce_error_node() {
  assert_tree!(
    SqliteDialect,
    "CREATE DATABASE mydb",
    r#"(ErrorNode
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
