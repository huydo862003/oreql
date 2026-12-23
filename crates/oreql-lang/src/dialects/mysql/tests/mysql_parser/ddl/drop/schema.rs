use super::*;

/// DROP SCHEMA removes a schema
#[test]
fn mysql__drop_schema__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP SCHEMA myschema",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// DROP SCHEMA IF EXISTS with existence guard
#[test]
fn mysql__drop_schema__if_exists__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP SCHEMA IF EXISTS myschema",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}
