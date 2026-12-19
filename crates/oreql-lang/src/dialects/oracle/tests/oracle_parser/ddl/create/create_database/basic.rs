use super::*;

#[test]
fn oracle__create_database__basic__should_parse() {
  assert_tree!(
    OracleDialect,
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
