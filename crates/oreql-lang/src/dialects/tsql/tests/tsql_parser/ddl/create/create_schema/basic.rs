use super::*;

#[test]
fn tsql__create_schema__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SCHEMA sales",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "sales"))"#
  );
}
