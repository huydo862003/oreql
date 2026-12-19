use super::*;

/// DROP DATABASE removes a database
#[test]
fn mysql__drop_database() {
  assert_tree!(
    MysqlDialect,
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

/// DROP DATABASE IF EXISTS with existence guard
#[test]
fn mysql__drop_database_if_exists() {
  assert_tree!(
    MysqlDialect,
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
