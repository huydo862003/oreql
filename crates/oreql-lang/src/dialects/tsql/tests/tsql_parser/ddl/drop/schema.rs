use super::*;

#[test]
fn tsql__drop_schema__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP SCHEMA myschema",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}
