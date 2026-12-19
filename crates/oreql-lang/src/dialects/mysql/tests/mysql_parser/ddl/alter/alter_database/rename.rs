use super::*;

/// ALTER DATABASE RENAME TO for renaming a database
#[test]
fn mysql__alter_database__rename() {
  assert_tree!(
    MysqlDialect,
    "ALTER DATABASE mydb RENAME TO newdb",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "mydb"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newdb")))"#
  );
}
