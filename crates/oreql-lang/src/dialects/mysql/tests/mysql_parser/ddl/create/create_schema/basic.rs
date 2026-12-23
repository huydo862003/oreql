use super::*;

/// CREATE SCHEMA with a simple name
#[test]
fn mysql__create_schema__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE SCHEMA myschema",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}
