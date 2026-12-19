use super::*;

#[test]
fn base__create_schema__with_if_not_exists__should_parse() {
  assert_tree!(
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
