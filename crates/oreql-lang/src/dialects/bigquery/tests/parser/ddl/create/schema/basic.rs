use super::*;

/// BigQuery CREATE SCHEMA IF NOT EXISTS (without options)
#[test]
fn bigquery__create_schema__if_not_exists__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE SCHEMA IF NOT EXISTS my_dataset",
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
  (Identifier "my_dataset"))"#
  );
}

/// BigQuery DROP SCHEMA IF EXISTS ... CASCADE
#[test]
fn bigquery__drop_schema__if_exists_cascade__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DROP SCHEMA IF EXISTS my_dataset CASCADE",
    r#"(DropSchemaStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "my_dataset")
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE")))"#
  );
}

/// BigQuery CREATE SCHEMA with OPTIONS for dataset properties
#[test]
fn bigquery__create_schema__with_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE SCHEMA IF NOT EXISTS mydataset OPTIONS(location='US')",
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
  (Identifier "mydataset")
  (Whitespace " ")
  (KeywordOptions "OPTIONS")
  (LParen "(")
  (Identifier "location")
  (Eq "=")
  (StringLiteral
    (String "'US'"))
  (RParen ")"))"#
  );
}
