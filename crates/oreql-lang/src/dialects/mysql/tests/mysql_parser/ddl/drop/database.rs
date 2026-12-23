use super::*;

/// DROP DATABASE removes a database
#[test]
fn mysql__drop_database__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP DATABASE mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// DROP DATABASE IF EXISTS with existence guard
#[test]
fn mysql__drop_database__if_exists__should_parse() {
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
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
