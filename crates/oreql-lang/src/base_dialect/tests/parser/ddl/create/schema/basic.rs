use super::*;

#[test]
fn base__create_schema__with_name__should_parse() {
  assert_tree!(
    "CREATE SCHEMA s",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/// CREATE SCHEMA AUTHORIZATION user - ISO SQL F031-02 schema owner shorthand (name inferred from user)
#[test]
fn base__create_schema__authorization_only__should_parse() {
  assert_tree!(
    "CREATE SCHEMA AUTHORIZATION alice",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}

/// CREATE SCHEMA name AUTHORIZATION user - ISO SQL F031-02 schema with explicit owner
#[test]
fn base__create_schema__name_and_authorization__should_parse() {
  assert_tree!(
    "CREATE SCHEMA my_schema AUTHORIZATION alice",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "my_schema")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "alice"))"#
  );
}
