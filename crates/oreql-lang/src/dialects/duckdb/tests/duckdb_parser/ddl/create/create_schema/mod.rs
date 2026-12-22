use super::*;

#[test]
fn duckdb__create_schema__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SCHEMA myschema",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn duckdb__create_schema__if_not_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}
