use super::*;

/// ALTER TRIGGER SET SCHEMA: move to another schema
#[test]
fn base__alter_trigger__set_schema__should_parse() {
  assert_tree!(
    "ALTER TRIGGER my_trigger SET SCHEMA myschema",
    r#"(AlterTriggerStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTrigger "TRIGGER")
  (Whitespace " ")
  (Identifier "my_trigger")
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
fn base__alter_trigger__set_schema_other__should_parse() {
  assert_tree!(
    "ALTER TRIGGER tr_insert SET SCHEMA private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}
