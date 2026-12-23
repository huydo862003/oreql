use super::*;

#[test]
fn redshift__create_schema__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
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
fn redshift__create_schema__authorization__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE SCHEMA myschema AUTHORIZATION alice",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

#[test]
fn redshift__create_schema__if_not_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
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

#[test]
fn redshift__create_schema__quota__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE SCHEMA myschema QUOTA 10 GB",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (QuotaProperty
    (Whitespace " ")
    (KeywordQuota "QUOTA")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))
    (Whitespace " ")
    (Identifier "GB")))"#
  );
}
