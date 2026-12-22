use super::*;

/// ALTER PROCEDURE SET SCHEMA: move to another schema
#[test]
fn base__alter_procedure__set_schema__should_parse() {
  assert_tree!(
    "ALTER PROCEDURE my_proc SET SCHEMA myschema",
    r#"(AlterProcedureStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "my_proc")
  (AlterSetSchemaClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordSchema "SCHEMA")
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}

#[test]
fn base__alter_procedure__set_schema_other__should_parse() {
  assert_tree!(
    "ALTER PROCEDURE usp_insert SET SCHEMA private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}
