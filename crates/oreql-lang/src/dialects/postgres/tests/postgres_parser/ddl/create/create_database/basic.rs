use super::*;

/// CREATE DATABASE basic
#[test]
fn postgres__create_database__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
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
