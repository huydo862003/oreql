use super::*;

/// ALTER SCHEMA RENAME TO for renaming a schema
#[test]
fn mysql__alter_schema__rename__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER SCHEMA myschema RENAME TO newschema",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}
