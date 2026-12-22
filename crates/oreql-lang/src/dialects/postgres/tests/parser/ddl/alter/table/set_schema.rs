use super::*;

#[test]
fn postgres__alter_table__set_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t SET SCHEMA public",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (KeywordPublic "public")))"#
  );
}

#[test]
fn postgres__alter_table__set_tablespace__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t SET TABLESPACE fast_ssd",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterSetTablespaceClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "fast_ssd")))"#
  );
}
