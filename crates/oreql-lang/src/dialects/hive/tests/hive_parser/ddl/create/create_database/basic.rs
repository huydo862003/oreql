use super::*;

#[test]
fn hive__create_database__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE DATABASE mydb"#,
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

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
