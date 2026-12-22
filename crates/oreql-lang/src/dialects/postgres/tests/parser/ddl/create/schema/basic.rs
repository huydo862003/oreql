use super::*;

/// CREATE SCHEMA with a simple name
#[test]
fn postgres__create_schema__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA myschema",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// CREATE SCHEMA AUTHORIZATION (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__create_schema__authorization__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA AUTHORIZATION username",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "username"))"#
  );
}

#[test]
fn postgres__create_schema__with_owner__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE SCHEMA myschema AUTHORIZATION myuser",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "myschema")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "myuser"))"#
  );
}
