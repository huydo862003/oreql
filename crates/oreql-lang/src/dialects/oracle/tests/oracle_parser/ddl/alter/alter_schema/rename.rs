use super::*;

#[test]
fn oracle__alter_schema__rename__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER SCHEMA s RENAME TO s2",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "s"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "s2")))"#
  );
}
