use super::*;

/// DROP DATABASE basic
#[test]
fn postgres__drop_database__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DATABASE mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

/// DROP DATABASE IF EXISTS
#[test]
fn postgres__drop_database__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DATABASE IF EXISTS mydb",
    r#"(DropDatabaseStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn postgres__drop_database__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP DATABASE IF EXISTS mydb WITH (FORCE)",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (KeywordForce "FORCE")
  (RParen ")"))"#
  );
}
