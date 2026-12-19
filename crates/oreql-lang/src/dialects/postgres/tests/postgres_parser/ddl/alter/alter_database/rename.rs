use super::*;

#[test]
fn postgres__alter_database__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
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
