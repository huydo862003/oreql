use super::*;

#[test]
fn base__create_schema__with_if_not_exists__should_parse() {
  assert_tree!(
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
fn base__create_schema__if_not_exists_other__should_parse() {
  assert_tree!(
    "CREATE SCHEMA IF NOT EXISTS private",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordPrivate "private"))"#
  );
}

#[test]
fn base__create_schema__if_not_exists_authorization__should_parse() {
  assert_tree!(
    "CREATE SCHEMA IF NOT EXISTS reporting AUTHORIZATION bob",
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
  (Identifier "reporting")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (Whitespace " ")
  (Identifier "bob"))"#
  );
}
