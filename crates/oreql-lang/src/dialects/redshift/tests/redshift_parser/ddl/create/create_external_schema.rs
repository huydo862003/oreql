use super::*;

#[test]
fn redshift__create_external_schema__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL SCHEMA s FROM DATA CATALOG DATABASE 'db' IAM_ROLE 'arn'",
    r#"(CreateExternalSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (Identifier "CATALOG")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (String "'db'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}

#[test]
fn redshift__create_external_schema__data_catalog__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL SCHEMA s FROM DATA CATALOG DATABASE 'mydb' IAM_ROLE 'arn'",
    r#"(CreateExternalSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (Identifier "CATALOG")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (String "'mydb'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}

#[test]
fn redshift__create_external_schema__hive_metastore__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE EXTERNAL SCHEMA s FROM HIVE METASTORE DATABASE 'mydb' URI 'thrift://host:9083' IAM_ROLE 'arn'",
    r#"(CreateExternalSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "HIVE")
  (Whitespace " ")
  (Identifier "METASTORE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (String "'mydb'")
  (Whitespace " ")
  (Identifier "URI")
  (Whitespace " ")
  (String "'thrift://host:9083'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}
