use super::*;

#[test]
fn base__alter_database__set_schema__should_parse() {
  assert_tree!(
    "ALTER DATABASE mydb SET SCHEMA newschema",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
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
fn base__alter_database__set_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER DATABASE staging SET SCHEMA private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}
