use super::*;

/// CREATE SCHEMA IF NOT EXISTS
#[test]
fn postgres__create_schema__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA IF NOT EXISTS myschema",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (SchemaReference
    (Whitespace " ")
    (Identifier "myschema")))"#
  );
}
