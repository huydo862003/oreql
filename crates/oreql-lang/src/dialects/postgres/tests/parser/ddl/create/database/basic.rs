use super::*;

/// CREATE DATABASE basic
#[test]
fn postgres__create_database__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DATABASE mydb",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn postgres__create_database__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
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
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
