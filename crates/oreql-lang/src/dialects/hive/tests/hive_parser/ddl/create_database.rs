use super::*;

#[test]
fn hive__create_database__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE DATABASE mydb",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (  (Identifier "mydb")"#
  );
}

#[test]
fn hive__create_database__if_not_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE DATABASE IF NOT EXISTS mydb",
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
  (  (Identifier "mydb")"#
  );
}

#[test]
fn hive__create_schema__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE SCHEMA mydb",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (  (Identifier "mydb")"#
  );
}
