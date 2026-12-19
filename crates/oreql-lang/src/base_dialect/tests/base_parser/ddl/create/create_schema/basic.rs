use super::*;

#[test]
fn base__create_schema__with_name__should_parse() {
  assert_tree!(
    "CREATE SCHEMA s",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "s")))"#
  );
}
