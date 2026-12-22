use super::*;

#[test]
fn base__create_database__with_name__should_parse() {
  assert_tree!(
    "CREATE DATABASE db",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "db"))"#
  );
}

#[test]
fn base__create_database__if_not_exists__should_parse() {
  assert_tree!(
    "CREATE DATABASE IF NOT EXISTS testdb",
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
  (Identifier "testdb"))"#
  );
}
