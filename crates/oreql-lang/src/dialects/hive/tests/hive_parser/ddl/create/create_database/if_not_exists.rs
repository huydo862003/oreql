use super::*;

#[test]
fn hive__create_database__if_not_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE DATABASE IF NOT EXISTS mydb"#,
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
