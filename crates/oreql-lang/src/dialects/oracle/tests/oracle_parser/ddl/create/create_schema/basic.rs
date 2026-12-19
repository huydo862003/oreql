use super::*;

#[test]
fn oracle__create_schema__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE SCHEMA myschema",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}
