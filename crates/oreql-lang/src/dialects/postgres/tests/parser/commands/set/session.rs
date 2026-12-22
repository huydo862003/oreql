use super::*;

#[test]
fn postgres__set__schema__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET SCHEMA 'myschema'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (StringLiteral
    (Whitespace " ")
    (String "'myschema'")))"#
  );
}

// Unsupported SET forms produce ErrorNode: one example covers all
#[test]
fn postgres__set__catalog__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET CATALOG mydb",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn postgres__set__session_authorization__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET SESSION AUTHORIZATION 'alice'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (KeywordAuthorization "AUTHORIZATION")
  (StringLiteral
    (Whitespace " ")
    (String "'alice'")))"#
  );
}

#[test]
fn postgres__set__role__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET ROLE admin",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

#[test]
fn postgres__set__role_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SET ROLE ALL",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}
