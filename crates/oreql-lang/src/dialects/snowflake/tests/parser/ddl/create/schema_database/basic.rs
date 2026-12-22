use super::*;

/// Snowflake CREATE SCHEMA and CREATE DATABASE
#[test]
fn snowflake__create_schema_database__basic__should_parse() {
  // CREATE SCHEMA
  assert_tree!(
    SnowflakeDialect,
    "CREATE SCHEMA s",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s"))"#
  );
  // CREATE SCHEMA IF NOT EXISTS
  assert_tree!(
    SnowflakeDialect,
    "CREATE SCHEMA IF NOT EXISTS s",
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
  (Identifier "s"))"#
  );
  // CREATE DATABASE
  assert_tree!(
    SnowflakeDialect,
    "CREATE DATABASE d",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "d"))"#
  );
  // CREATE DATABASE IF NOT EXISTS
  assert_tree!(
    SnowflakeDialect,
    "CREATE DATABASE IF NOT EXISTS d",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "d"))"#
  );
}
