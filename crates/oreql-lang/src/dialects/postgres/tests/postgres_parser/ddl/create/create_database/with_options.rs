use super::*;

#[test]
fn postgres__create_database__with_encoding__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DATABASE app_db WITH ENCODING = 'UTF8'",
    r#"(CreateDatabaseStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (DatabaseReference
    (Whitespace " ")
    (Identifier "app_db"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordEncoding "ENCODING")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'UTF8'")))"#
  );
}
