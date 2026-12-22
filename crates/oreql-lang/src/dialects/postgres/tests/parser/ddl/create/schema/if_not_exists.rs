use super::*;

/// CREATE SCHEMA IF NOT EXISTS
#[test]
fn postgres__create_schema__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA IF NOT EXISTS myschema",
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
  (Identifier "myschema"))"#
  );
}

#[test]
fn postgres__create_schema__if_not_exists_with_owner__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA IF NOT EXISTS myschema AUTHORIZATION myuser",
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
  (Identifier "myschema")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "myuser"))"#
  );
}

#[test]
fn postgres__create_schema__if_not_exists_quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA IF NOT EXISTS \"my_schema\"",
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
  (Identifier "\"my_schema\""))"#
  );
}
