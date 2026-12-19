use super::*;

#[test]
fn base__alter_schema__rename__should_parse() {
  assert_tree!(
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
