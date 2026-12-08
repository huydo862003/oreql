use super::*;

/* unsupported */

/// CREATE DATABASE is not supported in SQLite
#[test]
#[ignore]
fn create_database() {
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
