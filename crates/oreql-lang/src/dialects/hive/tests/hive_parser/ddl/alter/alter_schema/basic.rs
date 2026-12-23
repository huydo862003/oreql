use super::*;

#[test]
fn hive__alter_schema__rename__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER SCHEMA mydb RENAME TO newdb",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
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
