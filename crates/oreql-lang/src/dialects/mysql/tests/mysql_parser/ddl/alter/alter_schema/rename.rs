use super::*;

/// ALTER SCHEMA RENAME TO for renaming a schema
#[test]
fn mysql__alter_schema__rename() {
  assert_tree!(
    MysqlDialect,
    "ALTER SCHEMA myschema RENAME TO newschema",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "myschema"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}
