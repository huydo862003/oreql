use super::*;

#[test]
fn base__create_database__with_name__should_parse() {
  assert_tree!(
    "CREATE DATABASE db",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "db")))"#
  );
}
