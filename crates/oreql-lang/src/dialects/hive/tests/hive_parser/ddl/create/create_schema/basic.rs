use super::*;

#[test]
fn hive__create_schema__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE SCHEMA mydb"#,
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
