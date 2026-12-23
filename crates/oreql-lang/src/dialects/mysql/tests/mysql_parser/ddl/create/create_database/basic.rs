use super::*;

/// CREATE DATABASE with a simple name
#[test]
fn mysql__create_database__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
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
fn mysql__create_database__if_not_exists__should_parse() {
  assert_tree!(
    MysqlDialect,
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
