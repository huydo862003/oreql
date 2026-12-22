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
  (Whitespace " ")
  (Identifier "app_db")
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

#[test]
fn postgres__create_database__with_options_locale__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DATABASE mydb WITH LOCALE 'en_US.utf8' ENCODING 'UTF8'",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "LOCALE")
  (Whitespace " ")
  (String "'en_US.utf8'")
  (Whitespace " ")
  (KeywordEncoding "ENCODING")
  (Whitespace " ")
  (String "'UTF8'"))"#
  );
}

#[test]
fn postgres__create_database__with_options_connection_limit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE DATABASE mydb WITH CONNECTION LIMIT 100 ENCODING UTF8",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "CONNECTION")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Number "100")
  (Whitespace " ")
  (KeywordEncoding "ENCODING")
  (Whitespace " ")
  (Identifier "UTF8"))"#
  );
}
