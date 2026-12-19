use super::*;

#[test]
fn tsql__create_schema__authorization__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE SCHEMA sales AUTHORIZATION dbo",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (SchemaReference
    (Whitespace " ")
    (Identifier "sales"))
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "dbo"))"#
  );
}
