use super::*;

#[test]
fn postgres__alter_database__set_schema_other__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DATABASE app SET SCHEMA public",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "app")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}
