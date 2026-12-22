use super::*;

#[test]
fn postgres__create_extension__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE EXTENSION IF NOT EXISTS postgis",
    r#"(CreateExtensionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "postgis"))"#
  );
}

#[test]
fn postgres__create_extension__with_schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE EXTENSION pg_trgm WITH SCHEMA public",
    r#"(CreateExtensionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (Whitespace " ")
  (Identifier "pg_trgm")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordPublic "public"))"#
  );
}

#[test]
fn postgres__create_extension__schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE EXTENSION IF NOT EXISTS pgcrypto WITH SCHEMA public",
    r#"(CreateExtensionStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExtension "EXTENSION")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "pgcrypto")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordPublic "public"))"#
  );
}
