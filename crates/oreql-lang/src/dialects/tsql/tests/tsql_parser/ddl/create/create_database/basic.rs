use super::*;

#[test]
fn tsql__create_database__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE DATABASE app_db",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "app_db")))"#
  );
}
