use super::*;

/// CREATE SCHEMA with a simple name
#[test]
fn mysql__create_schema__basic() {
  assert_tree!(
    MysqlDialect,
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
