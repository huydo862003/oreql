use super::*;

/// SET SCHEMA - ISO SQL session context
#[test]
fn base__set__schema__should_parse() {
  assert_tree!(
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

/// SET CATALOG catalog_name - ISO SQL
#[test]
fn base__set__catalog__should_parse() {
  assert_tree!(
    "SET CATALOG mydb",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordCatalog "CATALOG")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// SET SESSION AUTHORIZATION user - ISO SQL
#[test]
fn base__set__session_authorization__should_parse() {
  assert_tree!(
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

/// SET NAMES charset - ISO SQL E021 / MySQL extension
#[test]
fn base__set__names__should_parse() {
  assert_tree!(
    "SET NAMES utf8",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNames "NAMES")
  (Whitespace " ")
  (Identifier "utf8"))"#
  );
}

/// SET NAMES charset COLLATE collation - ISO SQL E021
// COLLATE is treated as a binary operator on the charset expression
#[test]
fn base__set__names_collate__should_parse() {
  assert_tree!(
    "SET NAMES utf8 COLLATE utf8_general_ci",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordNames "NAMES")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "utf8")
    (Operator
      (Whitespace " ")
      (KeywordCollate "COLLATE"))
    (Whitespace " ")
    (Identifier "utf8_general_ci")))"#
  );
}

/// SET PATH schema_list - ISO SQL session path
#[test]
fn base__set__path__should_parse() {
  assert_tree!(
    "SET PATH myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordPath "PATH")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

/// SET ROLE role_name - ISO SQL
#[test]
fn base__set__role__should_parse() {
  assert_tree!(
    "SET ROLE admin",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "admin"))"#
  );
}

/// SET ROLE NONE - ISO SQL F431 role management, deactivate role
#[test]
fn base__set__role_none__should_parse() {
  assert_tree!(
    "SET ROLE NONE",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordRole "ROLE")
  (Whitespace " ")
  (Identifier "NONE"))"#
  );
}

/// SET ROLE ALL - ISO SQL F432 all roles active
#[test]
fn base__set__role_all__should_parse() {
  assert_tree!(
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

/// SET CONNECTION connection_name - ISO SQL F731
#[test]
fn base__set__connection__should_parse() {
  assert_tree!(
    "SET CONNECTION myconn",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordConnection "CONNECTION")
  (Whitespace " ")
  (Identifier "myconn"))"#
  );
}

/// SET SESSION CHARACTERISTICS AS TRANSACTION - ISO SQL F111 transaction characteristics
#[test]
fn base__set__session_characteristics__should_parse() {
  assert_tree!(
    "SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (KeywordCharacteristics "CHARACTERISTICS")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTransaction "TRANSACTION")
  (Whitespace " ")
  (Identifier "READ")
  (Whitespace " ")
  (KeywordOnly "ONLY"))"#
  );
}
