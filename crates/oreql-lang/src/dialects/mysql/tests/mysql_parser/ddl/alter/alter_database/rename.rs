use super::*;

/// ALTER DATABASE RENAME TO for renaming a database
#[test]
fn mysql__alter_database__rename__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER DATABASE mydb RENAME TO newdb",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newdb")))"#
  );
}
