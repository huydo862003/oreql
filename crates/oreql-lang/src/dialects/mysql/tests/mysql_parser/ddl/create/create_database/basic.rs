use super::*;

/// CREATE DATABASE with a simple name
#[test]
fn mysql__create_database__basic() {
  assert_tree!(
    MysqlDialect,
    "CREATE DATABASE mydb",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}
