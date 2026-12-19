use super::*;

/// DROP DATABASE basic
#[test]
fn postgres__drop_database__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DATABASE mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}

/// DROP DATABASE IF EXISTS
#[test]
fn postgres__drop_database__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DATABASE IF EXISTS mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb")))"#
  );
}
