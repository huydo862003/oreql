use super::*;

#[test]
fn base__alter_schema__set_schema__should_parse() {
  assert_tree!(
    "ALTER SCHEMA myschema SET SCHEMA newschema",
    r#"(AlterSchemaStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "newschema")))"#
  );
}

#[test]
fn base__alter_schema__set_schema_other__should_parse() {
  assert_tree!(
    "ALTER SCHEMA public SET SCHEMA private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}
